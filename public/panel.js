    const { createApp, ref, computed, onMounted, nextTick, watch } = Vue;

    /** 解析已保存的 customDomain（不在加载时自动改写存储值，仅用于表单展示） */
    function parseStoredCustomDomain(stored) {
      if (!stored || !String(stored).trim()) {
        return { scheme: 'https', host: '', port: '' };
      }
      let rest = String(stored).trim().replace(/\/+$/, '');
      let scheme = 'https';
      if (rest.toLowerCase().startsWith('http://')) {
        scheme = 'http';
        rest = rest.slice(7);
      } else if (rest.toLowerCase().startsWith('https://')) {
        rest = rest.slice(8);
      }
      let host = rest;
      let port = '';
      const portMatch = rest.match(/:(\d+)$/);
      if (portMatch && !rest.startsWith('[')) {
        host = rest.slice(0, -portMatch[0].length);
        port = portMatch[1];
      }
      return { scheme, host, port };
    }

    function stripPortFromHostname(input) {
      const raw = (input || '').trim().replace(/^https?:\/\//i, '').replace(/\/+$/, '');
      if (!raw) return '';
      if (raw.startsWith('[')) return raw;
      const idx = raw.lastIndexOf(':');
      if (idx > 0) {
        const maybePort = raw.slice(idx + 1);
        if (/^\d+$/.test(maybePort)) return raw.slice(0, idx);
      }
      return raw;
    }

    function buildCustomDomainFromFields(scheme, host, port) {
      const hostOnly = stripPortFromHostname(host);
      if (!hostOnly) return '';
      const p = String(port || '').trim();
      if (p) return `${scheme}://${hostOnly}:${p}`;
      return `${scheme}://${hostOnly}`;
    }

    function domainHostForReverseProxy(host) {
      return stripPortFromHostname(host);
    }

    function isNonStandardPublicEndpoint(scheme, port) {
      const p = String(port || '').trim();
      if (!p) return false;
      if (scheme === 'https' && p === '443') return false;
      if (scheme === 'http' && p === '80') return false;
      return true;
    }

    // 智能逆向解析器：从任意 Clash / Mihomo JS 预处理脚本提取配置与规则 (严格基于 JS 内容解析)
    function parseJsToConfig(code) {
      if (!code || typeof code !== 'string') return null;

      // 1. 严格检查各开关是否在 JS 脚本中真实声明与启用
      const enableTcpConcurrent = /["']?tcp-concurrent["']?\s*[:=]\s*true/i.test(code);
      const enableUnifiedDelay = /["']?unified-delay["']?\s*[:=]\s*true/i.test(code);
      const enableProcessStrict = /["']?find-process-mode["']?\s*[:=]\s*["']strict["']/i.test(code);
      
      let enableSniffer = false;
      if (/sniffer\s*[:=]/i.test(code)) {
        enableSniffer = !/enable\s*:\s*false/i.test(code);
      }

      const enableGeoSiteCn = /GEOSITE\s*,\s*cn\s*,\s*DIRECT/i.test(code);
      const enableGeoIpCn = /GEOIP\s*,\s*CN\s*,\s*DIRECT/i.test(code);

      // 兜底策略：优先读生成注释，再识别 MATCH。漏网之鱼组本身不代表 PROXY。
      let fallbackRule = 'DIRECT';
      const fallbackComment = code.match(/fallbackRule:\s*(DIRECT|PROXY)/i);
      if (fallbackComment) {
        fallbackRule = fallbackComment[1].toUpperCase();
      } else if (/MATCH\s*,\s*(\$\{targetProxyName\}|Proxy|PROXY|PROXIES|节点|🚀|选择)/i.test(code)) {
        fallbackRule = 'PROXY';
      } else if (/MATCH\s*,\s*DIRECT/i.test(code)) {
        fallbackRule = 'DIRECT';
      }

      // 主策略组名称自定义 (如 let targetProxyName = "节点选择")
      let customProxyGroupName = '';
      const customGroupMatch = code.match(/let\s+targetProxyName\s*=\s*["']([^"'\$]+)["']/i);
      if (customGroupMatch && customGroupMatch[1]) {
        customProxyGroupName = customGroupMatch[1].trim();
      }

      // 平台解析
      let targetPlatforms = ['macos', 'windows', 'ios', 'android'];
      const platformCommentMatch = code.match(/目标平台\s*[:：]\s*([^\r\n\(\)]+)/i);
      if (platformCommentMatch) {
        const list = platformCommentMatch[1].split(/[,， ]+/).map(s => s.trim().toLowerCase()).filter(Boolean);
        if (list.length > 0) targetPlatforms = list;
      }

      let enableAutoPlatformDetect = true;
      if (/UA\s*自动适配\s*[:：]\s*(关闭|false)/i.test(code)) {
        enableAutoPlatformDetect = false;
      }

      // 2. 提取 Fake-IP 过滤名单
      let fakeIpFilter = [];
      const fakeIpMatch = code.match(/["']?fake-ip-filter["']?\s*[:=]\s*\[([\s\S]*?)\]/i);
      if (fakeIpMatch) {
        const rawItems = fakeIpMatch[1].match(/["'`][^"'`\r\n]+["'`]/g) || [];
        fakeIpFilter = Array.from(new Set(rawItems.map(s => s.slice(1, -1).trim()).filter(Boolean)));
      }

      // 3. 提取 DNS 配置 (若 JS 未配置 DNS 则保留纯净状态)
      let nameservers = [];
      const nsMatch = code.match(/["']?nameserver["']?\s*[:=]\s*\[([\s\S]*?)\]/i);
      if (nsMatch) {
        const rawItems = nsMatch[1].match(/["'`][^"'`\r\n]+["'`]/g) || [];
        nameservers = Array.from(new Set(rawItems.map(s => s.slice(1, -1).trim()).filter(Boolean)));
      }
      if (nameservers.length === 0) nameservers = ['223.5.5.5', '119.29.29.29'];

      let fallbackDns = [];
      const fbMatch = code.match(/["']?fallback["']?\s*[:=]\s*\[([\s\S]*?)\]/i);
      if (fbMatch) {
        const rawItems = fbMatch[1].match(/["'`][^"'`\r\n]+["'`]/g) || [];
        fallbackDns = Array.from(new Set(rawItems.map(s => s.slice(1, -1).trim()).filter(Boolean)));
      }
      if (fallbackDns.length === 0) fallbackDns = ['https://1.1.1.1/dns-query', 'https://8.8.8.8/dns-query'];

      // 4. 提取 Clash 规则行 (IP-CIDR, PROCESS-NAME, DOMAIN-KEYWORD, DOMAIN-SUFFIX 等)
      const ruleRegex = /["'`]?(IP-CIDR|IP-CIDR6|PROCESS-NAME|DOMAIN-SUFFIX|DOMAIN-KEYWORD|DOMAIN|DOMAIN-REGEX)\s*,\s*([^,\s"'`]+)\s*,\s*([^,\s"'`]+)(?:\s*,\s*([^,\s"'`]+))?["'`]?/gi;
      
      let match;
      let enableNoResolve = /enableNoResolve:\s*true/i.test(code);
      const proxyIps = new Set(), proxyProcesses = new Set(), proxyKeywords = new Set(), proxyDomains = new Set();
      const directIps = new Set(), directProcesses = new Set(), directKeywords = new Set(), directDomains = new Set();

      while ((match = ruleRegex.exec(code)) !== null) {
        const type = match[1].toUpperCase();
        const value = match[2].trim();
        const target = match[3].trim();
        const opt = (match[4] || '').trim();

        if (!value) continue;

        const isDirect = /DIRECT/i.test(target);
        const isProxy = /\$\{targetProxyName\}|PROXY|Proxy|PROXIES|节点|🚀|选择/i.test(target);

        if (type === 'IP-CIDR' || type === 'IP-CIDR6') {
          if (isDirect) directIps.add(value);
          else if (isProxy) proxyIps.add(value);
          if (opt && opt.toLowerCase() === 'no-resolve') enableNoResolve = true;
        } else if (type === 'PROCESS-NAME') {
          if (isDirect) directProcesses.add(value);
          else if (isProxy) proxyProcesses.add(value);
        } else if (type === 'DOMAIN-KEYWORD' || type === 'DOMAIN-REGEX') {
          if (isDirect) directKeywords.add(value);
          else if (isProxy) proxyKeywords.add(value);
        } else if (type === 'DOMAIN-SUFFIX' || type === 'DOMAIN') {
          if (isDirect) directDomains.add(value);
          else if (isProxy) proxyDomains.add(value);
        }
      }

      // 5. 场景策略组识别
      const enableAiGroup = /🤖 AI 专线/i.test(code) || /openai\.com/i.test(code) || /chatgpt\.com/i.test(code);
      const enableMediaGroup = /🎬 国际流媒体/i.test(code) || /youtube\.com/i.test(code) || /netflix\.com/i.test(code);
      const enableTelegramGroup = /📲 Telegram/i.test(code) || /telegram\.org/i.test(code) || /91\.108\.4\.0/i.test(code);
      const enableGameGroup = /🎮 游戏平台/i.test(code) || /steampowered\.com/i.test(code);
      const enableAppleGroup = /🍎 Apple/i.test(code) || /apple\.com/i.test(code);
      const enableAdBlock = /🛑 广告拦截/i.test(code) || /category-ads-all/i.test(code) || /adservice\.google\.com/i.test(code);
      const enableFinalGroup = /🐟 漏网之鱼/i.test(code);
      const enableLoyalsoldier = /Loyalsoldier:\s*on/i.test(code) || /RULE-SET\s*,\s*proxy/i.test(code);

      return {
        mode: 'gui',
        fallbackRule,
        enableGeoSiteCn,
        enableGeoIpCn,
        enableSniffer,
        enableTcpConcurrent,
        enableNoResolve,
        enableUnifiedDelay,
        enableProcessStrict,
        customProxyGroupName,
        enableAiGroup,
        enableMediaGroup,
        enableTelegramGroup,
        enableGameGroup,
        enableAppleGroup,
        enableAdBlock,
        enableFinalGroup,
        enableLoyalsoldier,
        targetPlatforms,
        enableAutoPlatformDetect,
        nameservers,
        fallbackDns,
        proxyIps: Array.from(proxyIps),
        proxyProcesses: Array.from(proxyProcesses),
        proxyKeywords: Array.from(proxyKeywords),
        proxyDomains: Array.from(proxyDomains),
        directIps: Array.from(directIps),
        directProcesses: Array.from(directProcesses),
        directKeywords: Array.from(directKeywords),
        directDomains: Array.from(directDomains),
        fakeIpFilter
      };
    }

    // 可重用的规则卡片组件（支持搜索过滤、批量粘贴、格式校验）
    const RuleSectionCard = {
      props: ['title', 'placeholder', 'items', 'badgeColor', 'ruleType'],
      emits: ['change'],
      template: `
        <div class="mb-3 last:mb-0">
          <div v-if="title" class="text-xs font-semibold text-slate-300 mb-1.5 flex items-center justify-between gap-2">
            <span>{{ title }}</span>
            <span class="flex items-center gap-2 shrink-0">
              <span class="text-[11px] font-mono text-slate-500">{{ items ? items.length : 0 }} 个已添加</span>
              <button type="button" @click="batchEdit = !batchEdit"
                class="text-[10px] px-2 py-0.5 rounded-lg border cursor-pointer transition-colors"
                :class="batchEdit ? 'bg-cyan-500/15 border-cyan-500/40 text-cyan-300' : 'bg-slate-800 border-slate-700 text-slate-400 hover:text-white'">
                {{ batchEdit ? '返回标签视图' : '批量文本编辑' }}
              </button>
            </span>
          </div>

          <div class="space-y-1.5 mb-2.5">
            <div v-if="!batchEdit" class="flex gap-2">
              <input
                v-model="inputVal"
                @keydown.enter.prevent="addItems"
                :placeholder="placeholder"
                class="flex-1 bg-slate-950 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white placeholder-slate-500 focus:outline-none focus:border-cyan-500 transition-colors font-mono"
              />
              <button type="button" @click="addItems"
                class="bg-slate-800 hover:bg-slate-700 text-white text-xs px-4 py-2 rounded-xl border border-slate-700 transition-all cursor-pointer font-semibold shrink-0">
                添加
              </button>
            </div>

            <div v-if="items && items.length" class="relative">
              <input
                v-model="searchQuery"
                placeholder="🔍 搜索过滤已添加的项目..."
                class="w-full bg-slate-950/80 border border-slate-800/80 rounded-lg px-2.5 py-1 text-[11px] text-slate-300 placeholder-slate-600 focus:outline-none focus:border-cyan-500"
              />
            </div>
          </div>

          <div v-if="batchEdit" class="space-y-2">
            <textarea
              v-model="batchText"
              @blur="applyBatchText"
              rows="8"
              class="w-full bg-slate-950 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white font-mono focus:outline-none focus:border-cyan-500 custom-scrollbar"
              placeholder="每行一条；自动去重、去空行；支持整块粘贴"
            ></textarea>
            <div class="flex flex-wrap gap-2 text-[11px]">
              <button type="button" @click="applyBatchText" class="bg-cyan-500/15 hover:bg-cyan-500/25 text-cyan-300 border border-cyan-500/30 px-3 py-1.5 rounded-lg cursor-pointer">应用文本</button>
              <button type="button" @click="syncBatchFromItems" class="bg-slate-800 hover:bg-slate-700 text-slate-300 border border-slate-700 px-3 py-1.5 rounded-lg cursor-pointer">从列表刷新</button>
            </div>
          </div>

          <div v-else class="flex flex-wrap gap-1.5 max-h-56 overflow-y-auto custom-scrollbar p-1.5 bg-slate-950/40 rounded-xl border border-slate-850">
            <span
              v-for="item in filteredItems"
              :key="item"
              :class="badgeColor"
              class="inline-flex items-center gap-1.5 text-xs px-2.5 py-1 rounded-lg border font-mono transition-all group"
            >
              <span>{{ item }}</span>
              <button type="button" @click="removeItem(item)"
                class="text-slate-400 hover:text-rose-400 transition-colors cursor-pointer text-sm leading-none pl-0.5"
                title="删除">&times;</button>
            </span>
            <span v-if="!items || items.length === 0" class="text-xs text-slate-500 italic py-1 px-1">暂无项目，可在上方输入框添加</span>
            <span v-else-if="filteredItems.length === 0" class="text-xs text-slate-500 italic py-1 px-1">无匹配搜索项</span>
          </div>
        </div>
      `,
      setup(props, { emit }) {
        const inputVal = ref('');
        const searchQuery = ref('');
        const batchEdit = ref(false);
        const batchText = ref('');

        const filteredItems = computed(() => {
          if (!props.items) return [];
          if (!searchQuery.value.trim()) return props.items;
          const q = searchQuery.value.toLowerCase().trim();
          return props.items.filter(i => i.toLowerCase().includes(q));
        });

        const validateItem = (val) => {
          if (!val) return false;
          if (props.ruleType === 'domain') {
            return /^[a-zA-Z0-9_\u4e00-\u9fa5\.\-\+]+$/.test(val);
          }
          if (props.ruleType === 'ip') {
            return /^[0-9\.\:\/]+$/.test(val);
          }
          return true;
        };

        const dedupeLines = (lines) => {
          const seen = new Set();
          const out = [];
          for (const line of lines) {
            const t = line.trim();
            if (!t || seen.has(t)) continue;
            if (!validateItem(t)) continue;
            seen.add(t);
            out.push(t);
          }
          return out;
        };

        const syncBatchFromItems = () => {
          batchText.value = (props.items || []).join('\n');
        };

        const applyBatchText = () => {
          if (!props.items) return;
          const next = dedupeLines(batchText.value.split(/\r?\n/));
          props.items.splice(0, props.items.length, ...next);
          batchText.value = next.join('\n');
          emit('change');
        };

        watch(batchEdit, (on) => {
          if (on) syncBatchFromItems();
        });

        const addItems = () => {
          const raw = inputVal.value;
          if (!raw || !props.items) return;
          const tokens = dedupeLines(raw.split(/[\r\n, ]+/));
          let addedCount = 0;
          tokens.forEach(tok => {
            if (!props.items.includes(tok)) {
              props.items.unshift(tok);
              addedCount++;
            }
          });
          if (addedCount > 0) {
            inputVal.value = '';
            emit('change');
          }
        };

        const removeItem = (item) => {
          const idx = props.items.indexOf(item);
          if (idx !== -1) {
            props.items.splice(idx, 1);
            emit('change');
          }
        };

        return {
          inputVal, searchQuery, filteredItems, addItems, removeItem,
          batchEdit, batchText, applyBatchText, syncBatchFromItems
        };
      }
    };

    const UPDATE_REMINDER_SKIP_KEY = 'subhub_skip_update_reminder_version';

    const parseVersionParts = (v) => {
      if (!v) return [];
      return String(v)
        .trim()
        .replace(/^v/i, '')
        .split('.')
        .map((s) => parseInt(s, 10))
        .map((n) => (Number.isFinite(n) ? n : 0));
    };

    const compareVersions = (v1, v2) => {
      const p1 = parseVersionParts(v1);
      const p2 = parseVersionParts(v2);
      const len = Math.max(p1.length, p2.length);
      for (let i = 0; i < len; i++) {
        const n1 = p1[i] ?? 0;
        const n2 = p2[i] ?? 0;
        if (n1 > n2) return 1;
        if (n1 < n2) return -1;
      }
      return 0;
    };

    function subscriptionIsEnabled(sub) {
      return sub && sub.enabled !== false;
    }

    /** 展示顺序：启用在前、停用在后；组内保持 config.subscriptions 的保存顺序。 */
    function sortSubscriptionsForDisplay(subscriptions) {
      const enabled = [];
      const disabled = [];
      for (const sub of subscriptions || []) {
        if (!sub) continue;
        (subscriptionIsEnabled(sub) ? enabled : disabled).push(sub);
      }
      return enabled.concat(disabled);
    }

    function filterSubscriptionsByStatus(subscriptions, statusFilter) {
      const list = subscriptions || [];
      if (statusFilter === 'enabled') return list.filter(subscriptionIsEnabled);
      if (statusFilter === 'disabled') return list.filter((sub) => sub && !subscriptionIsEnabled(sub));
      return list;
    }

    /** 展示列表中同组内可交换的邻居下标；-1 表示不可移动（含启用/停用分界）。 */
    function displayMoveNeighborIndex(display, displayIndex, delta) {
      const neighborIndex = displayIndex + delta;
      if (neighborIndex < 0 || neighborIndex >= display.length) return -1;
      const current = display[displayIndex];
      const neighbor = display[neighborIndex];
      if (!current || !neighbor) return -1;
      if (subscriptionIsEnabled(current) !== subscriptionIsEnabled(neighbor)) return -1;
      return neighborIndex;
    }

    function canMoveSubscriptionInDisplay(display, id, delta) {
      const displayIndex = (display || []).findIndex((sub) => sub && sub.id === id);
      if (displayIndex < 0) return false;
      return displayMoveNeighborIndex(display, displayIndex, delta) >= 0;
    }

    function swapSubscriptionIdsInStorageOrder(storageIds, idA, idB) {
      const i = storageIds.indexOf(idA);
      const j = storageIds.indexOf(idB);
      if (i < 0 || j < 0 || i === j) return storageIds.slice();
      const next = storageIds.slice();
      next[i] = storageIds[j];
      next[j] = storageIds[i];
      return next;
    }

    function cloneConfigSnapshot(config) {
      if (!config) return null;
      try {
        return JSON.parse(JSON.stringify(config));
      } catch {
        return null;
      }
    }

    const SUBSCRIPTION_DIFF_KEYS = ['name', 'url', 'prefix', 'defaultRegion', 'customExpire', 'enabled', 'autoRefreshInterval'];

    function subscriptionPersistView(sub) {
      if (!sub) return null;
      return {
        name: String(sub.name || '').trim(),
        url: String(sub.url || '').trim(),
        prefix: String(sub.prefix || '').trim(),
        defaultRegion: String(sub.defaultRegion || '').trim(),
        customExpire: String(sub.customExpire || '').trim(),
        enabled: sub.enabled !== false,
        autoRefreshInterval: sub.autoRefreshInterval !== undefined ? Number(sub.autoRefreshInterval) : 60
      };
    }

    function subscriptionLabel(sub) {
      const name = (sub?.name || '').trim();
      if (name) return name;
      const url = (sub?.url || '').trim();
      if (url.length > 48) return `${url.slice(0, 45)}…`;
      return url || '未命名订阅';
    }

    function subscriptionStableKey(sub, index) {
      if (sub?.id) return `id:${sub.id}`;
      const view = subscriptionPersistView(sub);
      if (view && (view.name || view.url)) return `nu:${view.name}\0${view.url}`;
      return `idx:${index}`;
    }

    function normalizedStringList(list) {
      return Array.from(new Set((list || []).map((item) => String(item || '').trim()).filter(Boolean))).sort();
    }

    function listsEqual(a, b) {
      const left = normalizedStringList(a);
      const right = normalizedStringList(b);
      if (left.length !== right.length) return false;
      return left.every((item, idx) => item === right[idx]);
    }

    function pushRuleListDiff(changes, category, subLabel, baselineList, currentList) {
      const base = new Set(normalizedStringList(baselineList));
      const cur = new Set(normalizedStringList(currentList));
      const added = [...cur].filter((item) => !base.has(item));
      const removed = [...base].filter((item) => !cur.has(item));
      if (!added.length && !removed.length) return;
      const items = [];
      if (added.length) {
        const samples = added.slice(0, 5).map((t) => `+${t}`).join('、');
        const more = added.length > 5 ? ` 等共新增 ${added.length} 条` : `（新增 ${added.length} 条）`;
        items.push({ type: 'add', text: `${subLabel}新增 ${samples}${added.length > 5 ? more : ''}` });
      }
      if (removed.length) {
        const samples = removed.slice(0, 5).map((t) => `−${t}`).join('、');
        const more = removed.length > 5 ? ` 等共删除 ${removed.length} 条` : `（删除 ${removed.length} 条）`;
        items.push({ type: 'remove', text: `${subLabel}删除 ${samples}${removed.length > 5 ? more : ''}` });
      }
      if (items.length) changes.push({ category, items });
    }

    function pushBoolToggle(items, label, baselineVal, currentVal) {
      const before = baselineVal !== false;
      const after = currentVal !== false;
      if (before === after) return;
      items.push({
        type: 'toggle',
        text: `${label}：${after ? '开启' : '关闭'}（原先${before ? '开启' : '关闭'}）`
      });
    }

    function platformLabel(code) {
      const map = { macos: 'macOS', windows: 'Windows', ios: 'iOS', android: 'Android' };
      return map[code] || code;
    }

    function buildConfigChangeSummary(baseline, current) {
      const base = baseline || {};
      const cur = current || {};
      const changes = [];

      const subItems = [];
      const baseSubs = base.subscriptions || [];
      const curSubs = cur.subscriptions || [];
      const baseById = new Map();
      const curById = new Map();
      baseSubs.forEach((sub, index) => {
        if (sub?.id) baseById.set(sub.id, { sub, index });
      });
      curSubs.forEach((sub, index) => {
        if (sub?.id) curById.set(sub.id, { sub, index });
      });
      const matchedBaseIds = new Set();
      const matchedCurIds = new Set();

      for (const [id, entry] of curById) {
        if (!baseById.has(id)) {
          subItems.push({ type: 'add', text: `新增订阅「${subscriptionLabel(entry.sub)}」` });
          matchedCurIds.add(id);
        }
      }
      for (const [id, entry] of baseById) {
        if (!curById.has(id)) {
          subItems.push({ type: 'remove', text: `删除订阅「${subscriptionLabel(entry.sub)}」` });
          matchedBaseIds.add(id);
        }
      }
      for (const [id, curEntry] of curById) {
        const baseEntry = baseById.get(id);
        if (!baseEntry) continue;
        matchedBaseIds.add(id);
        matchedCurIds.add(id);
        const before = subscriptionPersistView(baseEntry.sub);
        const after = subscriptionPersistView(curEntry.sub);
        if (JSON.stringify(before) !== JSON.stringify(after)) {
          if (before.name !== after.name) {
            subItems.push({ type: 'toggle', text: `订阅改名：「${before.name || '未命名'}」→「${after.name || '未命名'}」` });
          } else if (before.url !== after.url) {
            subItems.push({ type: 'toggle', text: `订阅「${subscriptionLabel(curEntry.sub)}」链接已修改` });
          } else if (before.enabled !== after.enabled) {
            subItems.push({
              type: 'toggle',
              text: `订阅「${subscriptionLabel(curEntry.sub)}」${after.enabled ? '已启用' : '已停用'}`
            });
          } else {
            subItems.push({ type: 'toggle', text: `订阅「${subscriptionLabel(curEntry.sub)}」设置已调整` });
          }
        }
      }

      const baseOrder = baseSubs.map((sub, index) => subscriptionStableKey(sub, index));
      const curOrder = curSubs.map((sub, index) => subscriptionStableKey(sub, index));
      if (baseOrder.length && curOrder.length && baseOrder.join('\n') !== curOrder.join('\n')) {
        const onlyReorder = subItems.length === 0 || subItems.every((item) => !item.text.includes('新增') && !item.text.includes('删除'));
        if (onlyReorder || baseOrder.length === curOrder.length) {
          const sameMultiset = baseOrder.slice().sort().join('\n') === curOrder.slice().sort().join('\n');
          if (sameMultiset) {
            subItems.push({ type: 'toggle', text: '订阅顺序已调整' });
          }
        }
      }

      if (subItems.length) changes.push({ category: '订阅', items: subItems });

      const proxyRuleDefs = [
        { key: 'proxyDomains', label: '域名' },
        { key: 'proxyKeywords', label: '关键词' },
        { key: 'proxyIps', label: 'IP' },
        { key: 'proxyProcesses', label: '进程' }
      ];
      const directRuleDefs = [
        { key: 'directDomains', label: '域名' },
        { key: 'directKeywords', label: '关键词' },
        { key: 'directIps', label: 'IP' },
        { key: 'directProcesses', label: '进程' }
      ];
      for (const def of proxyRuleDefs) {
        pushRuleListDiff(changes, '分流规则 · 强制代理', `${def.label} `, base[def.key], cur[def.key]);
      }
      for (const def of directRuleDefs) {
        pushRuleListDiff(changes, '分流规则 · 直连', `${def.label} `, base[def.key], cur[def.key]);
      }

      const fakeItems = [];
      if (!listsEqual(base.fakeIpFilter, cur.fakeIpFilter)) {
        const baseSet = new Set(normalizedStringList(base.fakeIpFilter));
        const curSet = new Set(normalizedStringList(cur.fakeIpFilter));
        const added = [...curSet].filter((x) => !baseSet.has(x));
        const removed = [...baseSet].filter((x) => !curSet.has(x));
        if (added.length) {
          const samples = added.slice(0, 5).join('、');
          fakeItems.push({ type: 'add', text: `Fake-IP 排除新增：${samples}${added.length > 5 ? ` 等 ${added.length} 条` : ''}` });
        }
        if (removed.length) {
          const samples = removed.slice(0, 5).join('、');
          fakeItems.push({ type: 'remove', text: `Fake-IP 排除删除：${samples}${removed.length > 5 ? ` 等 ${removed.length} 条` : ''}` });
        }
      }
      if (fakeItems.length) changes.push({ category: 'Fake-IP', items: fakeItems });

      const dnsItems = [];
      if (!listsEqual(base.nameservers, cur.nameservers)) {
        dnsItems.push({ type: 'toggle', text: 'DNS 主解析服务器列表已修改' });
      }
      if (!listsEqual(base.fallbackDns, cur.fallbackDns)) {
        dnsItems.push({ type: 'toggle', text: 'DNS 后备解析（DoH 等）列表已修改' });
      }
      if (dnsItems.length) changes.push({ category: 'DNS', items: dnsItems });

      const sceneItems = [];
      const sceneGroupDefs = [
        { enableKey: 'enableAiGroup', label: '🤖 AI 专线' },
        { enableKey: 'enableMediaGroup', label: '🎬 国际流媒体' },
        { enableKey: 'enableTelegramGroup', label: '📲 Telegram' },
        { enableKey: 'enableGameGroup', label: '🎮 游戏平台' },
        { enableKey: 'enableAppleGroup', label: '🍎 Apple / 微软' },
        { enableKey: 'enableAdBlock', label: '广告拦截' },
        { enableKey: 'enableFinalGroup', label: '🐟 漏网之鱼' }
      ];
      for (const def of sceneGroupDefs) {
        pushBoolToggle(sceneItems, `场景组 ${def.label}`, base[def.enableKey], cur[def.enableKey]);
      }
      const poolDefs = [
        { key: 'scenarioAiPool', label: '🤖 AI 场景池' },
        { key: 'scenarioMediaPool', label: '🎬 流媒体场景池' },
        { key: 'scenarioTelegramPool', label: '📲 Telegram 场景池' },
        { key: 'scenarioGamePool', label: '🎮 游戏场景池' }
      ];
      for (const def of poolDefs) {
        const bPool = base[def.key] || {};
        const cPool = cur[def.key] || {};
        pushBoolToggle(sceneItems, `${def.label}`, bPool.enabled, cPool.enabled);
        if (!listsEqual(bPool.regions, cPool.regions)) {
          sceneItems.push({ type: 'toggle', text: `${def.label}地区筛选已修改` });
        }
        if (String(bPool.includeKeywords || '').trim() !== String(cPool.includeKeywords || '').trim()
          || String(bPool.excludeKeywords || '').trim() !== String(cPool.excludeKeywords || '').trim()) {
          sceneItems.push({ type: 'toggle', text: `${def.label}关键词条件已修改` });
        }
      }
      if (sceneItems.length) changes.push({ category: '场景策略', items: sceneItems });

      const kernelItems = [];
      const kernelToggles = [
        { key: 'enableSniffer', label: '域名嗅探' },
        { key: 'enableTcpConcurrent', label: 'TCP 并发' },
        { key: 'enableNoResolve', label: '跳过 DNS 解析 (no-resolve)' },
        { key: 'enableUnifiedDelay', label: '统一延迟测速' },
        { key: 'enableProcessStrict', label: '严格进程匹配' }
      ];
      for (const def of kernelToggles) {
        pushBoolToggle(kernelItems, def.label, base[def.key], cur[def.key]);
      }
      if (kernelItems.length) changes.push({ category: '内核调优', items: kernelItems });

      const policyItems = [];
      const baseFallback = String(base.fallbackRule || 'DIRECT').toUpperCase();
      const curFallback = String(cur.fallbackRule || 'DIRECT').toUpperCase();
      if (baseFallback !== curFallback) {
        const label = (v) => (v === 'PROXY' ? '走代理' : '直连');
        policyItems.push({ type: 'toggle', text: `兜底策略：${label(curFallback)}（原先${label(baseFallback)}）` });
      }
      pushBoolToggle(policyItems, 'GEOSITE 中国直连', base.enableGeoSiteCn, cur.enableGeoSiteCn);
      pushBoolToggle(policyItems, 'GEOIP 中国直连', base.enableGeoIpCn, cur.enableGeoIpCn);
      pushBoolToggle(policyItems, 'Loyalsoldier 规则集', base.enableLoyalsoldier, cur.enableLoyalsoldier);
      const baseMain = (base.customProxyGroupName || '').trim();
      const curMain = (cur.customProxyGroupName || '').trim();
      if (baseMain !== curMain) {
        policyItems.push({
          type: 'toggle',
          text: `主策略组名称：${curMain || '默认「节点选择」'}（原先 ${baseMain || '默认'}）`
        });
      }
      const basePlatforms = normalizedStringList(base.targetPlatforms);
      const curPlatforms = normalizedStringList(cur.targetPlatforms);
      if (basePlatforms.join(',') !== curPlatforms.join(',')) {
        policyItems.push({
          type: 'toggle',
          text: `目标平台：${curPlatforms.map(platformLabel).join('、') || '无'}（原先 ${basePlatforms.map(platformLabel).join('、') || '无'}）`
        });
      }
      pushBoolToggle(policyItems, 'UA 自动识别平台', base.enableAutoPlatformDetect, cur.enableAutoPlatformDetect);
      if (policyItems.length) changes.push({ category: '基础策略', items: policyItems });

      const speedItems = [];
      if (base.healthProbeLayer !== cur.healthProbeLayer) {
        const layerLabel = (v) => (v === 'http' ? '端口+可用性' : '只测端口');
        speedItems.push({ type: 'toggle', text: `健康检查：${layerLabel(cur.healthProbeLayer)}（原先 ${layerLabel(base.healthProbeLayer)}）` });
      }
      pushBoolToggle(speedItems, '快速生成（跳过测速）', base.fastGenerate, cur.fastGenerate);
      pushBoolToggle(speedItems, '剔除无效节点', base.enableDeadNodeFilter, cur.enableDeadNodeFilter);
      pushBoolToggle(speedItems, '按延迟排序', base.enableLatencySort, cur.enableLatencySort);
      pushBoolToggle(speedItems, '节点去重', base.deduplicateNodes, cur.deduplicateNodes);
      if ((base.autoTestScope || 'all') !== (cur.autoTestScope || 'all')) {
        const scopeLabel = (v) => (v === 'custom' ? '指定地区' : '全地区');
        speedItems.push({ type: 'toggle', text: `自动测速范围：${scopeLabel(cur.autoTestScope)}` });
      }
      if (!listsEqual(base.excludedAutoTestNodes, cur.excludedAutoTestNodes)) {
        speedItems.push({ type: 'toggle', text: '自动测速排除节点列表已修改' });
      }
      if (speedItems.length) changes.push({ category: '测速与节点', items: speedItems });

      const renameItems = [];
      pushBoolToggle(renameItems, '自动加国旗', base.enableAutoFlags, cur.enableAutoFlags);
      pushBoolToggle(renameItems, '清洗广告/倍率', base.enableCleanAdAndRate, cur.enableCleanAdAndRate);
      pushBoolToggle(renameItems, 'GeoIP 查国家', base.enableGeoIpLookup, cur.enableGeoIpLookup);
      const baseRules = (base.customRenameRules || []).length;
      const curRules = (cur.customRenameRules || []).length;
      if (baseRules !== curRules) {
        renameItems.push({ type: 'toggle', text: `自定义重命名规则：${curRules} 条（原先 ${baseRules} 条）` });
      }
      if (renameItems.length) changes.push({ category: '节点命名', items: renameItems });

      const modeBase = base.mode === 'custom' ? 'custom' : 'gui';
      const modeCur = cur.mode === 'custom' ? 'custom' : 'gui';
      if (modeBase !== modeCur) {
        changes.push({
          category: '编辑模式',
          items: [{ type: 'toggle', text: `已切换为${modeCur === 'custom' ? '自定义 JS' : '图形界面'}模式` }]
        });
      }
      const scriptBase = String(base.customScript || '');
      const scriptCur = String(cur.customScript || '');
      if (scriptBase !== scriptCur) {
        changes.push({
          category: '自定义脚本',
          items: [{ type: 'toggle', text: 'JS 脚本有改动' }]
        });
      }

      return changes;
    }

    const app = createApp({
      components: { RuleSectionCard },
      setup() {
        const savedToken = localStorage.getItem('rule_hub_token') || '';
        const savedIsGuest = localStorage.getItem('subhub_is_guest') === 'true';
        let savedUser = { username: '', role: 'user', isGuest: false };
        if (savedIsGuest) {
          savedUser = { username: '本地离线访客', role: 'guest', isGuest: true };
        } else {
          try {
            const uStr = localStorage.getItem('rule_hub_user');
            if (uStr) savedUser = JSON.parse(uStr);
          } catch {}
        }

        const isLoggedIn = ref(!!savedToken || savedIsGuest);
        const token = ref(savedToken);
        const currentUser = ref(savedUser);
        const storageMode = ref(localStorage.getItem('subhub_storage_mode') || (savedIsGuest ? 'local' : 'cloud'));
        const isGuest = ref(savedIsGuest);
        const purgingCloud = ref(false);
        const showPromoteModal = ref(false);
        const showBoundaryModal = ref(false);
        const startChoice = ref(localStorage.getItem('subhub_start_choice') || '');
        const showStartChooser = computed(() => startChoice.value !== 'cloud');
        const showBackupMenu = ref(false);
        const showSavePreview = ref(false);
        const savePreview = ref(null);
        const savePreviewBusy = ref(false);
        const savePreviewValidationCache = ref(null);
        const SAVE_PREVIEW_FETCH_TIMEOUT_MS = 20000;

        const subscriptionsPreviewFingerprint = () => {
          const subs = (config.value.subscriptions || []).map((s) => ({
            e: s?.enabled !== false,
            u: s?.url ?? '',
            n: s?.name ?? '',
            t: s?.type ?? ''
          }));
          return JSON.stringify(subs);
        };

        const buildSavePreviewFromValidation = (validation, previewChanges, enabledSubscriptions) => {
          const summary = validation.summary || {};
          const audit = validation.duplicateAudit;
          return {
            local: false,
            loading: false,
            loadingGroups: false,
            validationOk: true,
            enabledSubscriptions: summary.enabledSubscriptions ?? enabledSubscriptions,
            nodes: summary.nodes ?? 0,
            rules: summary.rules ?? 0,
            policyGroups: summary.proxyGroupNames || [],
            regionGroups: summary.regionGroups || [],
            warnings: validation.warnings || [],
            duplicateText: formatDuplicateAudit(audit),
            changes: previewChanges,
            previewError: ''
          };
        };
        const duplicateAudit = ref(null);
        const duplicateScanBusy = ref(false);
        const dismissedAlerts = ref({});
        const promoteForm = ref({ username: '', password: '', confirmPassword: '' });
        const compilingLocalTarget = ref('');
        const authMode = ref('login'); // 'login' | 'register'
        const usernameInput = ref('');
        const passwordInput = ref('');
        const registerPasswordConfirm = ref('');
        const loading = ref(false);
        const saving = ref(false);
        const activeTab = ref('subs'); // Default to Subs tab
        const settingsSection = ref('storage');
        const SETTINGS_SECTION_DEFS = [
          { id: 'storage', label: '存储模式', adminOnly: false },
          { id: 'users', label: '用户管理', adminOnly: true },
          { id: 'domain', label: '域名与 HTTPS', adminOnly: false },
          { id: 'backup', label: '备份', adminOnly: true },
          { id: 'version', label: '版本更新', adminOnly: false },
        ];
        const settingsMenuItems = computed(() => {
          const isAdmin = currentUser.value?.role === 'admin';
          return SETTINGS_SECTION_DEFS.filter((item) => !item.adminOnly || isAdmin);
        });
        const visibleSettingsSection = computed(() => {
          if (activeTab.value === 'users') return 'users';
          return settingsSection.value;
        });
        const ensureValidSettingsSection = () => {
          const allowed = settingsMenuItems.value.map((item) => item.id);
          if (!allowed.includes(settingsSection.value)) {
            settingsSection.value = allowed[0] || 'storage';
          }
        };
        const selectSettingsSection = (id) => {
          settingsSection.value = id;
        };
        const guiSection = ref('basics');
        const GUI_SECTION_DEFS = [
          { id: 'basics', label: '基础策略', adminOnly: false },
          { id: 'scenes', label: '场景策略组', adminOnly: false },
          { id: 'advanced', label: '内核与 DNS', adminOnly: false },
          { id: 'custom', label: '自定义规则', adminOnly: false },
          { id: 'misc', label: 'Fake-IP 排除名单', adminOnly: false },
        ];
        const guiMenuItems = computed(() => {
          const isAdmin = currentUser.value?.role === 'admin';
          return GUI_SECTION_DEFS.filter((item) => !item.adminOnly || isAdmin);
        });
        const visibleGuiSection = computed(() => guiSection.value);
        const ensureValidGuiSection = () => {
          const allowed = guiMenuItems.value.map((item) => item.id);
          if (guiSection.value === 'proxy' || guiSection.value === 'direct') {
            guiSection.value = 'custom';
          }
          if (!allowed.includes(guiSection.value)) {
            guiSection.value = allowed[0] || 'basics';
          }
        };
        const selectGuiSection = (id) => {
          guiSection.value = id;
        };
        const proxyTab = ref('domain');  // 'domain' | 'keyword' | 'ip' | 'process'
        const directTab = ref('domain'); // 'domain' | 'keyword' | 'ip' | 'process'
        const showDnsConfig = ref(false);
        const showCoreConfig = ref(false);
        const showExtraSubFormats = ref(false);
        const clientCategory = ref('rules'); // 'rules' | 'subs' | 'faq'
        const clientRulesSubTab = ref('verge'); // 'verge' | 'mihomo_party' | 'stash'
        const clientSubsSubTab = ref('clash'); // 'clash' | 'shadowrocket' | 'singbox' | 'surge'
        const isDirty = ref(false);
        const savedConfigBaseline = ref(null);
        const commitSavedConfigBaseline = () => {
          savedConfigBaseline.value = cloneConfigSnapshot(config.value);
        };
        const computeSavePreviewChanges = () => buildConfigChangeSummary(savedConfigBaseline.value, config.value);

        const availableAutoTestRegions = [
          { code: 'HK', name: '香港', flag: '🇭🇰' },
          { code: 'JP', name: '日本', flag: '🇯🇵' },
          { code: 'SG', name: '新加坡', flag: '🇸🇬' },
          { code: 'US', name: '美国', flag: '🇺🇸' },
          { code: 'TW', name: '台湾', flag: '🇹🇼' },
          { code: 'KR', name: '韩国', flag: '🇰🇷' },
          { code: 'GB', name: '英国', flag: '🇬🇧' },
          { code: 'DE', name: '德国', flag: '🇩🇪' },
          { code: 'FR', name: '法国', flag: '🇫🇷' },
          { code: 'CA', name: '加拿大', flag: '🇨🇦' },
          { code: 'AU', name: '澳大利亚', flag: '🇦🇺' }
        ];

        const emptyScenarioPool = () => ({ enabled: false, regions: [], includeKeywords: '', excludeKeywords: '' });
        const scenarioPoolScenes = [
          { key: 'ai', poolKey: 'scenarioAiPool', enableKey: 'enableAiGroup', label: '🤖 AI 专线', includePlaceholder: '如: GPT|OpenAI|Claude', excludePlaceholder: '如: 2x|家宽' },
          { key: 'media', poolKey: 'scenarioMediaPool', enableKey: 'enableMediaGroup', label: '🎬 国际流媒体', includePlaceholder: '如: NF|Netflix|解锁|Disney', excludePlaceholder: '如: 3x|慢速' },
          { key: 'telegram', poolKey: 'scenarioTelegramPool', enableKey: 'enableTelegramGroup', label: '📲 Telegram', includePlaceholder: '如: IEPL|专线|低延迟', excludePlaceholder: '如: 流媒体|Emby' },
          { key: 'game', poolKey: 'scenarioGamePool', enableKey: 'enableGameGroup', label: '🎮 游戏平台', includePlaceholder: '如: 游戏|Game|UDP', excludePlaceholder: '如: 下载|大流量' }
        ];

        const ensureScenarioPool = (poolKey) => {
          if (!config.value[poolKey] || typeof config.value[poolKey] !== 'object') {
            config.value[poolKey] = emptyScenarioPool();
          }
          const pool = config.value[poolKey];
          if (!Array.isArray(pool.regions)) pool.regions = [];
          if (pool.includeKeywords == null) pool.includeKeywords = '';
          if (pool.excludeKeywords == null) pool.excludeKeywords = '';
          if (typeof pool.enabled !== 'boolean') pool.enabled = false;
          return pool;
        };

        const toggleScenarioPool = (poolKey, enabled) => {
          const pool = ensureScenarioPool(poolKey);
          pool.enabled = !!enabled;
          markDirty();
          scheduleRulePreviewRefresh();
        };

        const isScenarioPoolRegionSelected = (poolKey, code) => {
          return ensureScenarioPool(poolKey).regions.includes(code);
        };

        const toggleScenarioPoolRegion = (poolKey, code) => {
          const pool = ensureScenarioPool(poolKey);
          const idx = pool.regions.indexOf(code);
          if (idx >= 0) pool.regions.splice(idx, 1);
          else pool.regions.push(code);
          markDirty();
        };

        const setScenarioPoolRegions = (poolKey, codes) => {
          ensureScenarioPool(poolKey).regions = [...codes];
          markDirty();
        };

        const updateScenarioPoolField = (poolKey, field, value) => {
          ensureScenarioPool(poolKey)[field] = value;
          markDirty();
        };

        const rulePreviewQuery = ref('netflix.com');
        const rulePreviewHit = ref(null);
        const ruleConflictHints = ref([]);
        const rulePreviewLoading = ref(false);
        const ruleGeositeLoaded = ref(false);
        const builtinRulesView = ref(null);
        const showBuiltinRulesPanel = ref(false);
        const builtinRulesLoading = ref(false);
        let rulePreviewTimer = null;

        const CONFLICT_LIST_MAP = {
          proxy_domain: 'proxyDomains',
          proxy_keyword: 'proxyKeywords',
          proxy_ip: 'proxyIps',
          proxy_process: 'proxyProcesses',
          direct_domain: 'directDomains',
          direct_keyword: 'directKeywords',
          direct_ip: 'directIps',
          direct_process: 'directProcesses',
          fake_ip_filter: 'fakeIpFilter',
        };

        const ruleGeositeSourceLabel = (src) => {
          if (src === 'full') return '完整 geosite.dat';
          if (src === 'sample') return '内置样例库（离线/降级）';
          return '非 GEOSITE 规则';
        };

        const scheduleRulePreviewRefresh = () => {
          if (rulePreviewTimer) clearTimeout(rulePreviewTimer);
          rulePreviewTimer = setTimeout(() => { refreshRulePreview(); }, 450);
        };

        const refreshRulePreview = async () => {
          rulePreviewLoading.value = true;
          try {
            const res = await fetch('/api/rules/preview', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({
                query: rulePreviewQuery.value || '',
                config: config.value
              })
            });
            if (!res.ok) throw new Error('preview failed');
            const data = await res.json();
            rulePreviewHit.value = data.hit || null;
            ruleConflictHints.value = data.conflicts || [];
            ruleGeositeLoaded.value = !!data.geositeLoaded;
            if (!builtinRulesView.value) {
              refreshBuiltinRules();
            }
          } catch (e) {
            rulePreviewHit.value = {
              inputKind: 'domain',
              matchedRule: null,
              policy: null,
              note: '规则预览暂时不可用（请确认服务已启动）'
            };
          } finally {
            rulePreviewLoading.value = false;
          }
        };

        const refreshBuiltinRules = async () => {
          builtinRulesLoading.value = true;
          try {
            const res = await fetch('/api/rules/builtin', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ config: config.value })
            });
            if (!res.ok) throw new Error('builtin failed');
            const data = await res.json();
            builtinRulesView.value = data.builtin || null;
          } catch (e) {
            builtinRulesView.value = null;
          } finally {
            builtinRulesLoading.value = false;
          }
        };

        const toggleBuiltinRulesPanel = async () => {
          showBuiltinRulesPanel.value = !showBuiltinRulesPanel.value;
          if (showBuiltinRulesPanel.value) {
            await refreshBuiltinRules();
          }
        };

        const refreshGeositeCache = async () => {
          try {
            const res = await fetch('/api/rules/geosite/refresh', { method: 'POST' });
            const data = await res.json();
            if (data.success) {
              showToast(`geosite.dat 已更新（${data.categories} 个分类）`);
              refreshRulePreview();
            } else {
              showToast(data.error || 'geosite 更新失败', 'error');
            }
          } catch (e) {
            showToast('geosite 更新失败', 'error');
          }
        };

        const removeConflictHintEntry = (hint) => {
          if (!hint || !hint.removable) return;
          const listKey = CONFLICT_LIST_MAP[hint.customKind];
          if (!listKey || !config.value[listKey]) return;
          const arr = config.value[listKey];
          const idx = arr.indexOf(hint.customValue);
          if (idx !== -1) {
            arr.splice(idx, 1);
            markDirty();
            refreshRulePreview();
            showToast(`已移除：${hint.customValue}`);
          }
        };

        const removableConflictHints = computed(() =>
          (ruleConflictHints.value || []).filter(h => h.removable)
        );

        const cleanupAllRemovableConflicts = () => {
          const hints = removableConflictHints.value.slice();
          if (!hints.length) return;
          let removed = 0;
          for (const hint of hints) {
            const listKey = CONFLICT_LIST_MAP[hint.customKind];
            if (!listKey || !config.value[listKey]) continue;
            const arr = config.value[listKey];
            const idx = arr.indexOf(hint.customValue);
            if (idx !== -1) {
              arr.splice(idx, 1);
              removed++;
            }
          }
          if (removed > 0) {
            markDirty();
            refreshRulePreview();
            showToast(`已一键清理 ${removed} 条冗余规则`);
          }
        };

        const ruleAssistantOpen = ref(false);
        const ruleAssistantInput = ref('');
        const ruleAssistantLoading = ref(false);
        const ruleAssistantMessages = ref([]);
        const ruleAssistantLastUndo = ref(null);
        const lastRuleAssistantUserInput = ref('');
        const ruleAssistantExamples = [
          'speedtest.cn 走直连',
          'https://chat.openai.com',
          'WeChat.exe',
          '网易爆米花'
        ];

        const resetRuleAssistantThread = () => {
          ruleAssistantMessages.value = [{
            id: 'welcome',
            role: 'assistant',
            message: '你好，我是纯本地的规则配置助手。输入域名、URL、进程名或一句中文指令，我会分析当前命中与冲突，并给出可一键写入的 Proxy / Direct 方案。',
            actions: [],
            ambiguousChoices: [],
            hit: null
          }];
          ruleAssistantInput.value = '';
          ruleAssistantLastUndo.value = null;
        };

        const openRuleAssistant = () => {
          if (!ruleAssistantMessages.value.length) resetRuleAssistantThread();
          ruleAssistantOpen.value = true;
        };

        const closeRuleAssistant = () => {
          ruleAssistantOpen.value = false;
        };

        const clearRuleAssistantChat = () => {
          resetRuleAssistantThread();
        };

        const ruleAssistantFetchHeaders = () => {
          const headers = { 'Content-Type': 'application/json' };
          if (token.value && !currentUser.value?.isGuest) {
            headers.Authorization = `Bearer ${token.value}`;
          }
          return headers;
        };

        const pushRuleAssistantUserBubble = (text) => {
          ruleAssistantMessages.value.push({
            id: `u-${Date.now()}`,
            role: 'user',
            text
          });
        };

        const pushRuleAssistantAssistantCard = (result) => {
          ruleAssistantMessages.value.push({
            id: `a-${Date.now()}`,
            role: 'assistant',
            message: result.message || '',
            status: result.status,
            hit: result.hit || null,
            relevantConflicts: result.relevantConflicts || [],
            actions: result.actions || [],
            ambiguousChoices: result.ambiguousChoices || []
          });
        };

        const runRuleAssistantAnalyze = async (text, asType) => {
          ruleAssistantLoading.value = true;
          try {
            const body = { input: text, config: config.value };
            if (asType) body.asType = asType;
            const res = await fetch('/api/rules/assistant/analyze', {
              method: 'POST',
              headers: ruleAssistantFetchHeaders(),
              body: JSON.stringify(body)
            });
            const data = await res.json();
            if (!res.ok || !data.success) throw new Error(data.error || 'analyze failed');
            pushRuleAssistantAssistantCard(data.result || {});
          } catch (e) {
            ruleAssistantMessages.value.push({
              id: `err-${Date.now()}`,
              role: 'assistant',
              message: '分析失败，请确认服务已启动并重试。',
              actions: [],
              ambiguousChoices: [],
              hit: null
            });
          } finally {
            ruleAssistantLoading.value = false;
          }
        };

        const submitRuleAssistantInput = async (rawText, asType) => {
          const text = (rawText ?? ruleAssistantInput.value).trim();
          if (!text || ruleAssistantLoading.value) return;
          lastRuleAssistantUserInput.value = text;
          pushRuleAssistantUserBubble(text);
          ruleAssistantInput.value = '';
          await runRuleAssistantAnalyze(text, asType);
        };

        const ruleAssistantPickAmbiguous = async (choice) => {
          const text = lastRuleAssistantUserInput.value.trim();
          if (!text) return;
          await runRuleAssistantAnalyze(text, choice.asType);
        };

        const mergeAssistantConfigLocally = async (nextConfig, silent) => {
          if (!nextConfig) return false;
          const prev = JSON.parse(JSON.stringify(config.value));
          config.value = { ...config.value, ...nextConfig };
          ruleAssistantLastUndo.value = prev;
          markDirty();
          if (currentUser.value?.isGuest || storageMode.value === 'local') {
            const ok = await saveConfig(true);
            return ok;
          }
          return true;
        };

        const applyRuleAssistantAction = async (action, label) => {
          if (ruleAssistantLoading.value || !action) return;
          ruleAssistantLoading.value = true;
          try {
            const body = {
              action,
              config: config.value,
              revision: config.value.revision ?? 0
            };
            const headers = ruleAssistantFetchHeaders();
            if (headers.Authorization) {
              headers['X-Config-Revision'] = String(config.value.revision ?? 0);
            }
            const res = await fetch('/api/rules/assistant/apply', {
              method: 'POST',
              headers,
              body: JSON.stringify(body)
            });
            const data = await res.json();
            if (!res.ok || !data.success) {
              showToast(data.error || '应用失败', 'error');
              return;
            }
            if (data.persisted && typeof data.config?.revision === 'number') {
              config.value = data.config;
              isDirty.value = false;
            } else {
              await mergeAssistantConfigLocally(data.config, true);
            }
            ruleAssistantLastUndo.value = data.undoConfig || ruleAssistantLastUndo.value;
            scheduleRulePreviewRefresh();
            ruleAssistantMessages.value.push({
              id: `ok-${Date.now()}`,
              role: 'system',
              text: `已保存${label ? `：${label}` : ''}。前往 Clash 客户端刷新订阅即可生效。`,
              canUndo: !!ruleAssistantLastUndo.value
            });
          } catch (e) {
            showToast('网络错误，未能应用规则', 'error');
          } finally {
            ruleAssistantLoading.value = false;
          }
        };

        const undoRuleAssistantLast = async () => {
          const snap = ruleAssistantLastUndo.value;
          if (!snap) return;
          config.value = snap;
          markDirty();
          if (currentUser.value?.isGuest || storageMode.value === 'local') {
            await saveConfig(true);
          } else if (token.value) {
            await saveConfig(true);
          }
          ruleAssistantLastUndo.value = null;
          scheduleRulePreviewRefresh();
          ruleAssistantMessages.value.push({
            id: `undo-${Date.now()}`,
            role: 'system',
            text: '已撤销刚才的规则助手操作。',
            canUndo: false
          });
        };

        const isRegionSelectedForAutoTest = (code) => {
          if (!config.value || !config.value.autoTestRegions) return ['HK', 'JP', 'SG', 'US'].includes(code);
          return config.value.autoTestRegions.includes(code);
        };

        const toggleRegionInAutoTest = (code) => {
          if (!config.value.autoTestRegions) config.value.autoTestRegions = ['HK', 'JP', 'SG', 'US'];
          const idx = config.value.autoTestRegions.indexOf(code);
          if (idx >= 0) {
            config.value.autoTestRegions.splice(idx, 1);
          } else {
            config.value.autoTestRegions.push(code);
          }
          markDirty();
        };

        const selectCommonRegions = () => {
          config.value.autoTestRegions = ['HK', 'JP', 'SG', 'US'];
          markDirty();
        };

        const selectAllRegions = () => {
          config.value.autoTestRegions = availableAutoTestRegions.map(r => r.code);
          markDirty();
        };

        const isNodeInAutoTest = (node) => {
          if (!node || !config.value) return true;
          const excluded = config.value.excludedAutoTestNodes || [];
          return !excluded.includes(node.name) && !excluded.includes(node.rawName);
        };

        const toggleNodeAutoTest = (node) => {
          if (!config.value.excludedAutoTestNodes) config.value.excludedAutoTestNodes = [];
          const identifier = node.name || node.rawName;
          const idx = config.value.excludedAutoTestNodes.indexOf(identifier);
          if (idx >= 0) {
            config.value.excludedAutoTestNodes.splice(idx, 1);
          } else {
            config.value.excludedAutoTestNodes.push(identifier);
          }
          markDirty();
        };

        const bulkSetAutoTest = (nodes, participate) => {
          if (!config.value.excludedAutoTestNodes) config.value.excludedAutoTestNodes = [];
          nodes.forEach(n => {
            const id = n.name || n.rawName;
            const idx = config.value.excludedAutoTestNodes.indexOf(id);
            if (participate && idx >= 0) {
              config.value.excludedAutoTestNodes.splice(idx, 1);
            } else if (!participate && idx === -1) {
              config.value.excludedAutoTestNodes.push(id);
            }
          });
          markDirty();
        };

        const countAutoTestInSub = (nodes) => {
          if (!nodes || !nodes.length) return 0;
          return nodes.filter(n => isNodeInAutoTest(n)).length;
        };

        const resetAllExcludedNodes = () => {
          config.value.excludedAutoTestNodes = [];
          markDirty();
        };

        // 订阅管理状态
        const refreshingSubs = ref(false);
        const showSubModal = ref(false);
        const subForm = ref({ id: '', name: '', url: '', prefix: '', defaultRegion: '', customExpire: '', enabled: true, autoRefreshInterval: 60 });
        const activeInspectSubId = ref(null);
        const inspectLoading = ref(false);
        const inspectNodesList = ref([]);

        const toggleInspectNodes = async (sub) => {
          if (activeInspectSubId.value === sub.id) {
            activeInspectSubId.value = null;
            inspectNodesList.value = [];
            return;
          }
          activeInspectSubId.value = sub.id;
          inspectLoading.value = true;
          inspectNodesList.value = [];
          try {
            const res = await fetch(`/api/subscriptions/${sub.id}/nodes`, {
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            const data = await res.json();
            if (res.ok && data.nodes) {
              inspectNodesList.value = data.nodes;
              if (data.nodesCount !== undefined) {
                sub.nodesCount = data.nodesCount;
              }
            } else {
              showToast(data.error || '获取节点列表失败', 'error');
            }
          } catch (err) {
            showToast('请求节点信息异常', 'error');
          } finally {
            inspectLoading.value = false;
          }
        };
        const subtTesting = ref(false);
        const subTestResult = ref(null);

        // 系统版本管理与多版本发布中心状态
        const versionInfo = ref({
          currentVersion: '',
          latestVersion: '',
          hasUpdate: false,
          releaseNotes: '',
          publishedAt: '',
          commitHash: '',
          repoUrl: 'https://github.com/wm1634208243/sub-hub',
          isDocker: false,
          isGit: true,
          checked: false,
          checkError: null,
          lastCheckTime: '',
          versions: []
        });
        const checkingVersion = ref(false);
        const updatingSystem = ref(false);
        const updateLogs = ref('');
        const showVersionModal = ref(false);
        const showUpdateModal = ref(false);
        const showAutoUpdateDialog = ref(false);
        const updatePromptSkippedThisVisit = ref(false);
        const expandedVersions = ref({});
        const targetUpdateVersion = ref('');
        const targetUpdateType = ref('upgrade'); // 'upgrade' | 'rollback'
        const targetUpdateName = ref('');

        const toggleVersionDetails = (ver) => {
          expandedVersions.value[ver] = !expandedVersions.value[ver];
        };

        const cleanMarkdownInline = (text) =>
          String(text || '')
            .replace(/\*\*(.*?)\*\*/g, '$1')
            .replace(/`([^`]+)`/g, '$1')
            .trim();

        const getVersionHighlights = (v) => {
          if (!v) return [];
          const isGeneric = (list) => {
            if (!list || !list.length) return true;
            if (list.length === 2 && list[0].includes('官方 GitHub') && list[1].includes('点击右侧升级')) return true;
            return false;
          };

          const mapCleanHighlights = (list) =>
            list.map((item) => cleanMarkdownInline(item)).filter(Boolean);

          if (v.highlights && v.highlights.length && !isGeneric(v.highlights)) {
            return mapCleanHighlights(v.highlights);
          }

          // Dynamically extract from changelogZh bullets
          if (v.changelogZh) {
            const lines = v.changelogZh.split('\n');
            const extracted = [];
            for (const l of lines) {
              const trim = l.trim();
              if (trim.startsWith('- ') || trim.startsWith('* ')) {
                const bullet = trim.replace(/^[-*]\s+/, '').trim();
                const clean = cleanMarkdownInline(bullet);
                if (clean && !clean.includes('点击右侧升级按钮') && extracted.length < 6) {
                  extracted.push(clean);
                }
              }
            }
            if (extracted.length > 0) return extracted;
          }

          return mapCleanHighlights(v.highlights || []);
        };

        const renderChangelogHtml = (text) => {
          if (!text) return '';
          let html = String(text)
            .replace(/&/g, '&amp;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;');

          html = html.replace(/^### (.*$)/gim, '<div class="font-bold text-cyan-400 text-xs mt-1 mb-1.5 pb-1 border-b border-slate-800/80">$1</div>');
          html = html.replace(/^## (.*$)/gim, '<div class="font-bold text-cyan-300 text-sm mt-2 mb-1 pb-1 border-b border-slate-800/80">$1</div>');
          html = html.replace(/\*\*(.*?)\*\*/g, '<strong class="text-white font-semibold">$1</strong>');
          html = html.replace(
            /`([^`\n]+)`/g,
            '<code class="px-1 py-0.5 rounded bg-slate-800/90 text-cyan-200 font-mono text-[10px] border border-slate-700/50">$1</code>'
          );
          html = html.replace(/^[-*] (.*$)/gim, '<div class="flex items-start gap-1.5 my-1 text-slate-300"><span class="text-cyan-400 font-bold shrink-0">•</span><span>$1</span></div>');

          return html;
        };

        const openVersionModal = () => {
          showVersionModal.value = true;
          if (!versionInfo.value.checked) {
            fetchVersionInfo(false, true);
          }
        };

        const getSkippedUpdateReminderVersion = () =>
          localStorage.getItem(UPDATE_REMINDER_SKIP_KEY) || '';

        const maybeShowAutoUpdatePrompt = () => {
          if (currentUser.value?.role !== 'admin' || !isLoggedIn.value || isGuest.value) return;
          if (updatePromptSkippedThisVisit.value) return;
          const vi = versionInfo.value;
          if (!vi.checked || vi.checkError || !vi.hasUpdate) return;
          const latest = vi.latestVersion;
          if (!latest || compareVersions(latest, vi.currentVersion) <= 0) return;
          if (getSkippedUpdateReminderVersion() === latest) return;
          showAutoUpdateDialog.value = true;
        };

        const dismissUpdatePromptThisVisit = () => {
          updatePromptSkippedThisVisit.value = true;
          showAutoUpdateDialog.value = false;
        };

        const dismissUpdateReminderForVersion = () => {
          const latest = versionInfo.value.latestVersion;
          if (latest) {
            localStorage.setItem(UPDATE_REMINDER_SKIP_KEY, latest);
          }
          showAutoUpdateDialog.value = false;
        };

        const startAutoUpdateFromPrompt = () => {
          showAutoUpdateDialog.value = false;
          const latest = versionInfo.value.latestVersion;
          const versions = versionInfo.value.versions || [];
          const verObj =
            versions.find((v) => v.version === latest && v.actionType === 'upgrade') ||
            versions.find((v) => v.isLatest) ||
            { version: latest, actionType: 'upgrade', name: `v${latest}` };
          openSystemUpdateConfirm(verObj);
        };

        const triggerAdminAutoUpdateCheck = async () => {
          if (currentUser.value?.role !== 'admin' || !token.value) return;
          await fetchVersionInfo(true, true, { autoPrompt: true });
        };

        const versionHasDisplayableNotes = (v) => {
          if (!v) return false;
          const highlights = getVersionHighlights(v);
          if (highlights && highlights.length) return true;
          if (v.changelogZh && String(v.changelogZh).trim()) return true;
          return false;
        };

        const pendingUpgradeVersions = computed(() => {
          const cur = versionInfo.value.currentVersion;
          if (!cur) return [];
          const versions = versionInfo.value.versions || [];
          return versions
            .filter((v) => v && v.version && compareVersions(v.version, cur) > 0)
            .sort((a, b) => compareVersions(b.version, a.version));
        });

        const autoUpdateHasReleaseNotes = computed(() =>
          pendingUpgradeVersions.value.some((v) => versionHasDisplayableNotes(v))
        );

        // 修改密码表单与明密文切换状态
        const pwdForm = ref({ oldPassword: '', newPassword: '', confirmPassword: '' });
        const showLoginPassword = ref(false);
        const showRegisterPassword = ref(false);
        const showRegisterConfirmPassword = ref(false);
        const showOldPassword = ref(false);
        const showNewPassword = ref(false);
        const showConfirmPassword = ref(false);

        // 有效期输入 (YYYY-MM-DD)
        const tokenExpiryInput = ref('');

        // 访问日志
        const logs = ref([]);

        // Admin 用户管理
        const adminUsers = ref([]);
        const loadingUsers = ref(false);
        const newUser = ref({ username: '', password: '', role: 'user' });

        // 管理员重置用户密码状态
        const showAdminResetPwdModal = ref(false);
        const resetTargetUsername = ref('');
        const resetPwdForm = ref({ password: '', confirmPassword: '' });
        const showResetPassword = ref(false);
        const showResetConfirmPassword = ref(false);
        const submittingResetPwd = ref(false);

        // 封禁管理状态
        const showBanModal = ref(false);
        const banTargetUser = ref(null);
        const banDurationType = ref('1h'); // '10m', '1h', '24h', '7d', '30d', 'permanent', 'custom'
        const banCustomUntil = ref('');
        const banReason = ref('');

        // 系统全局设置 & 域名绑定状态
        const systemSettings = ref({
          customDomain: '',
          enableHttpsRedirect: false,
          allowRegistration: true,
          serverPort: 3000,
          updatedAt: null
        });
        const domainScheme = ref('https');
        const domainHost = ref('');
        const domainPort = ref('');
        const testingDns = ref(false);
        const dnsTestResult = ref(null);
        const savingDomain = ref(false);
        const domainGuideTab = ref('cloudflare'); // 'cloudflare' | 'caddy' | 'nginx'

        // 一键 SSL 证书与自动化反向代理状态
        const showSslModal = ref(false);
        const sslEngine = ref('caddy'); // 'caddy' | 'nginx' | 'direct'
        const sslPort = ref('443');
        const sslModalTab = ref('caddy'); // 'caddy' | 'cloudflare' | 'custom' | 'direct'
        const customCertPem = ref('');
        const customKeyPem = ref('');
        const savingCustomCert = ref(false);
        const generatingSelfSigned = ref(false);
        const provisioningSsl = ref(false);
        const sslProvisionLogs = ref('');
        const sslProvisionSuccess = ref(false);

        // Universal SubConverter 订阅转换状态
        const converterForm = ref({
          url: '',
          target: 'clash',
          emoji: true,
          udp: true,
          skipCertVerify: false,
          preserveUserInfo: true,
          include: '',
          exclude: '',
          template: 'default'
        });
        const converting = ref(false);
        const convertResult = ref(null);

        const converterTargetFormats = [
          { key: 'clash', icon: '🌟', title: 'Clash / Mihomo', desc: '完整聚合 YAML (含分流与DNS)' },
          { key: 'clash_proxies', icon: '⚡', title: 'Clash 节点列表', desc: '仅生成 proxies: 纯节点片段' },
          { key: 'singbox', icon: '📦', title: 'Sing-Box', desc: '标准 JSON (v1.10+ Outbounds)' },
          { key: 'base64', icon: '🚀', title: 'Shadowrocket', desc: '小火箭 / V2Ray Base64 订阅' },
          { key: 'surge', icon: '⚡', title: 'Surge', desc: 'Surge 4/5 代理与分流配置' },
          { key: 'loon', icon: '🎈', title: 'Loon', desc: 'Loon 代理与分流配置' },
          { key: 'quanx', icon: '🔮', title: 'Quantumult X', desc: 'Quantumult X 配置文件' },
          { key: 'raw', icon: '📋', title: '纯节点明文', desc: '单行输出 vless/vmess/ss 原始链接' }
        ];

        let editorInstance = null;

        const config = ref({
          mode: 'gui',
          subscriptionToken: '',
          tokenExpiresAt: null,
          fallbackRule: 'DIRECT',
          enableGeoSiteCn: true,
          enableGeoIpCn: true,
          enableSniffer: true,
          enableTcpConcurrent: true,
          enableNoResolve: true,
          enableUnifiedDelay: true,
          enableProcessStrict: true,
          customProxyGroupName: '',
          enableAiGroup: true,
          enableMediaGroup: true,
          enableTelegramGroup: true,
          enableGameGroup: true,
          enableAppleGroup: true,
          scenarioAiPool: { enabled: false, regions: [], includeKeywords: '', excludeKeywords: '' },
          scenarioMediaPool: { enabled: false, regions: [], includeKeywords: '', excludeKeywords: '' },
          scenarioTelegramPool: { enabled: false, regions: [], includeKeywords: '', excludeKeywords: '' },
          scenarioGamePool: { enabled: false, regions: [], includeKeywords: '', excludeKeywords: '' },
          enableAdBlock: true,
          enableFinalGroup: true,
          enableLoyalsoldier: true,
          targetPlatforms: ['macos', 'windows', 'ios', 'android'],
          enableAutoPlatformDetect: true,
          subscriptions: [],
          enableAutoFlags: true,
          enableCleanAdAndRate: true,
          enableGeoIpLookup: true,
          enableDeadNodeFilter: false,
          enableLatencySort: false,
          deduplicateNodes: true,
          alertWebhookUrl: '',
          quotaAlertPercent: 80,
          expireAlertDays: 7,
          healthProbeLayer: 'tcp',
          deadNodeAction: 'drop',
          fastGenerate: false,
          urlTestUrl: 'http://cp.cloudflare.com/generate_204',
          urlTestInterval: 300,
          urlTestTolerance: 50,
          urlTestLazy: true,
          latencyTimeoutMs: 2000,
          customRenameRules: [],
          nameservers: ['223.5.5.5', '119.29.29.29'],
          fallbackDns: ['https://1.1.1.1/dns-query', 'https://8.8.8.8/dns-query'],
          proxyIps: [],
          proxyProcesses: [],
          proxyKeywords: [],
          proxyDomains: [],
          directIps: [],
          directProcesses: [],
          directKeywords: [],
          directDomains: [],
          fakeIpFilter: [],
          customScript: ''
        });

        const plannedVisibleGroups = computed(() => {
          const current = config.value || {};
          const main = (current.customProxyGroupName || '').trim() || '🚀 节点选择';
          const groups = [main];
          if (current.enableAiGroup !== false) groups.push('🤖 AI 专线');
          if (current.enableMediaGroup !== false) groups.push('🎬 国际流媒体');
          if (current.enableTelegramGroup !== false) groups.push('📲 Telegram');
          if (current.enableGameGroup !== false) groups.push('🎮 游戏平台');
          if (current.enableAppleGroup !== false) groups.push('🍎 Apple / 微软');
          if (current.enableFinalGroup !== false) groups.push('🐟 漏网之鱼');
          groups.push('有节点的国家 · 自动切换');
          groups.push('🌐 未识别 · 自动切换');
          return groups;
        });
        const autoTestFoldHint = computed(() => {
          const scope = config.value.autoTestScope === 'custom' ? '指定地区' : '全地区';
          const excluded = (config.value.excludedAutoTestNodes || []).length;
          return excluded ? `${scope} · 已排除 ${excluded} 个` : scope;
        });
        const renameFoldHint = computed(() => {
          const flags = config.value.enableAutoFlags !== false ? '国旗开' : '国旗关';
          const clean = config.value.enableCleanAdAndRate !== false ? '清洗开' : '清洗关';
          const rules = (config.value.customRenameRules || []).length;
          return `${flags} · ${clean} · ${rules} 条替换`;
        });
        const speedFoldHint = computed(() => {
          const layer = config.value.healthProbeLayer === 'http' ? '端口+可用性' : '只测端口';
          const fast = config.value.fastGenerate ? '快速生成' : '生成时测速';
          return `${layer} · ${fast}`;
        });
        const probeEstimateText = computed(() => {
          const nodes = (config.value.subscriptions || [])
            .filter(sub => sub && sub.enabled !== false)
            .reduce((sum, sub) => sum + (Number(sub.nodesCount) || 0), 0);
          const timeout = Math.min(10000, Math.max(250, Number(config.value.latencyTimeoutMs) || 2000));
          const batches = Math.max(1, Math.ceil((nodes || 1) / 64));
          const multiplier = config.value.healthProbeLayer === 'http' ? 2 : 1;
          const seconds = Math.max(1, Math.round((batches * timeout * multiplier) / 1000));
          if (!nodes) return `还没有节点数。打开测速后，每一批大约 ${Math.max(1, Math.round(timeout / 1000))} 秒。`;
          return `大约 ${nodes} 个节点，服务器测完大概 ${seconds} 秒。快速生成会跳过这一步，剔除和排序这次也不生效。`;
        });

        // 节点重命名与国旗注入实时测试器
        const testSampleNodeName = ref('香港 01 专线 (1.5x)');
        const testSampleServerHost = ref('1.1.1.1');

        // 服务端连通性与延迟测速状态
        const healthTesting = ref(false);
        const healthResults = ref(null);
        const subscriptionRefreshStatuses = ref({});

        const loadSubscriptionRefreshStatuses = async () => {
          if (!token.value) return;
          try {
            const res = await fetch('/api/subscriptions/refresh-status', {
              method: 'POST',
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            if (res.ok) subscriptionRefreshStatuses.value = (await res.json()).statuses || {};
          } catch { /* 状态接口短暂不可用时保留上次结果 */ }
        };
        setInterval(loadSubscriptionRefreshStatuses, 60000);

        const runNodeHealthCheck = async () => {
          if (currentUser.value.isGuest || storageMode.value === 'local' || !token.value) {
            showToast('立即测速需要登录云端账号', 'warning');
            return;
          }
          healthTesting.value = true;
          try {
            const res = await fetch('/api/nodes/health', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({
                timeoutMs: config.value.latencyTimeoutMs || 2000,
                forceRefresh: true,
                probeLayer: config.value.healthProbeLayer === 'http' ? 'http' : 'tcp',
                probeUrl: config.value.urlTestUrl || 'http://cp.cloudflare.com/generate_204'
              })
            });
            const data = await res.json();
            if (res.ok) {
              healthResults.value = data;
              showToast(`⚡ 测速完成！存活: ${data.aliveCount} / 离线: ${data.deadCount} (均延迟 ${data.avgLatency}ms)`);
            } else {
              showToast(data.error || '测速失败', 'error');
            }
          } catch (e) {
            showToast('网络错误，测速失败', 'error');
          } finally {
            healthTesting.value = false;
          }
        };

        // 订阅源列表排序：启用的订阅排在前面，停用的排在末尾（仅展示，不改保存顺序）
        const sortedSubscriptions = computed(() => sortSubscriptionsForDisplay(config.value?.subscriptions));
        const subscriptionStatusFilter = ref('all');
        const displaySubscriptions = computed(() =>
          filterSubscriptionsByStatus(sortedSubscriptions.value, subscriptionStatusFilter.value)
        );
        const canReorderSubscriptions = computed(() => subscriptionStatusFilter.value === 'all');
        const selectedSubIds = ref({});
        const revealedSubUrls = ref({});
        const shareQr = ref('');
        const confirmDialog = ref(null);
        let confirmResolver = null;
        const backupExported = ref(localStorage.getItem('subhub_backup_exported') === '1');
        const backupReminderDismissed = ref(false);
        const isLocalWorkspace = computed(() => currentUser.value.isGuest || storageMode.value === 'local');
        const showBackupReminder = computed(() => isLocalWorkspace.value && (config.value.subscriptions || []).length > 0 && !backupExported.value && !backupReminderDismissed.value);
        const localRecordSummary = computed(() => {
          const enabled = (config.value.subscriptions || []).filter(sub => sub && sub.enabled !== false);
          const updated = enabled.map(sub => sub.updatedAt).filter(Boolean).sort().at(-1) || '';
          return {
            enabled: enabled.length,
            nodes: enabled.reduce((sum, sub) => sum + (Number(sub.nodesCount) || 0), 0),
            failed: enabled.filter(sub => sub.status === 'error').length,
            updated
          };
        });
        const askConfirm = (opts) => new Promise((resolve) => {
          confirmResolver = resolve;
          confirmDialog.value = opts;
        });
        const settleConfirm = (accepted) => {
          const resolve = confirmResolver;
          confirmResolver = null;
          confirmDialog.value = null;
          if (resolve) resolve(!!accepted);
        };
        const configHistoryPickerDialog = ref(null);
        let configHistoryPickResolver = null;
        const askConfigHistoryPick = ({ history, retention }) => new Promise((resolve) => {
          configHistoryPickResolver = resolve;
          configHistoryPickerDialog.value = { history, retention };
        });
        const settleConfigHistoryPick = (index) => {
          const resolve = configHistoryPickResolver;
          configHistoryPickResolver = null;
          configHistoryPickerDialog.value = null;
          if (resolve) resolve(index);
        };
        const formatConfigHistorySavedAt = (savedAt) => {
          try {
            return new Date(savedAt).toLocaleString();
          } catch {
            return String(savedAt);
          }
        };
        const toggleSubSelection = (id, checked) => {
          selectedSubIds.value = { ...selectedSubIds.value, [id]: !!checked };
        };
        const swapSubscriptionsById = (idA, idB) => {
          const list = config.value.subscriptions || [];
          const i = list.findIndex((sub) => sub.id === idA);
          const j = list.findIndex((sub) => sub.id === idB);
          if (i < 0 || j < 0 || i === j) return;
          const tmp = list[i];
          list[i] = list[j];
          list[j] = tmp;
          markDirty();
        };
        const canMoveSubscription = (id, delta) => {
          if (!canReorderSubscriptions.value) return false;
          return canMoveSubscriptionInDisplay(sortedSubscriptions.value, id, delta);
        };
        const moveSubscription = (id, delta) => {
          if (!canReorderSubscriptions.value) return;
          const display = sortedSubscriptions.value;
          const displayIndex = display.findIndex((sub) => sub.id === id);
          if (displayIndex < 0) return;
          const neighborIndex = displayMoveNeighborIndex(display, displayIndex, delta);
          if (neighborIndex < 0) return;
          swapSubscriptionsById(id, display[neighborIndex].id);
        };
        const dragSubId = ref(null);
        const dragOverSubId = ref(null);
        const onSubDragStart = (id, event) => {
          if (!canReorderSubscriptions.value) {
            event.preventDefault();
            return;
          }
          dragSubId.value = id;
          if (event.dataTransfer) {
            event.dataTransfer.effectAllowed = 'move';
            event.dataTransfer.setData('text/plain', String(id));
          }
        };
        const onSubDragEnd = () => {
          dragSubId.value = null;
          dragOverSubId.value = null;
        };
        const subscriptionById = (subId) =>
          (sortedSubscriptions.value || []).find((sub) => String(sub.id) === String(subId));
        const onSubDragOver = (id, event) => {
          event.preventDefault();
          if (!dragSubId.value || String(dragSubId.value) === String(id)) {
            dragOverSubId.value = null;
            return;
          }
          const source = subscriptionById(dragSubId.value);
          const target = subscriptionById(id);
          if (!source || !target || subscriptionIsEnabled(source) !== subscriptionIsEnabled(target)) {
            if (event.dataTransfer) event.dataTransfer.dropEffect = 'none';
            dragOverSubId.value = null;
            return;
          }
          if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
          dragOverSubId.value = id;
        };
        const onSubDragLeave = (id) => {
          if (dragOverSubId.value === id) dragOverSubId.value = null;
        };
        const onSubDrop = (targetId, event) => {
          event.preventDefault();
          if (!canReorderSubscriptions.value) return;
          const sourceId = dragSubId.value || (event.dataTransfer && event.dataTransfer.getData('text/plain'));
          onSubDragEnd();
          if (!sourceId || String(sourceId) === String(targetId)) return;
          const source = subscriptionById(sourceId);
          const target = subscriptionById(targetId);
          if (!source || !target || subscriptionIsEnabled(source) !== subscriptionIsEnabled(target)) return;
          swapSubscriptionsById(source.id, target.id);
        };
        const bulkSubscriptions = async (enabled) => {
          const list = config.value.subscriptions || [];
          const picked = list.filter(sub => selectedSubIds.value[sub.id]);
          const targets = picked.length ? picked : list;
          if (!targets.length) return;
          if (!enabled) {
            const ok = await askConfirm({
              title: '停用订阅',
              body: picked.length
                ? `停用选中的 ${targets.length} 个订阅。它们独有的节点也会从生成结果里消失。`
                : `没有勾选，将停用全部 ${targets.length} 个订阅。生成结果里不会再有这些节点。`,
              confirmLabel: '停用'
            });
            if (!ok) return;
          }
          targets.forEach(sub => { sub.enabled = enabled; });
          markDirty();
          await saveConfig(true);
        };

        const addRenameRule = () => {
          if (!config.value.customRenameRules) config.value.customRenameRules = [];
          config.value.customRenameRules.push({ search: '', replace: '', isRegex: false, enabled: true });
          markDirty();
        };

        const removeRenameRule = (idx) => {
          if (config.value.customRenameRules) {
            config.value.customRenameRules.splice(idx, 1);
            markDirty();
          }
        };

        // Keep in sync with src/engine/renamer.rs REGION_FLAGS (word-boundary ISO / IATA tokens).
        const REGION_FLAGS_DICT = [
          { code: 'HK', flag: '🇭🇰', regex: /(香港|HongKong|Hong Kong|\bHK\b|HKG|HKT|HKBN)/i },
          { code: 'TW', flag: '🇹🇼', regex: /(台湾|臺灣|Taiwan|\bTW\b|TaiWan|TWN|Hinet)/i },
          { code: 'JP', flag: '🇯🇵', regex: /(日本|东京|大阪|埼玉|Japan|\bJP\b|Tokyo|Osaka|\bNRT\b|\bHND\b|\bKIX\b)/i },
          { code: 'SG', flag: '🇸🇬', regex: /(新加坡|狮城|Singapore|\bSG\b|\bSIN\b|\bSGP\b)/i },
          { code: 'US', flag: '🇺🇸', regex: /(美国|美國|洛杉矶|硅谷|西雅图|达拉斯|芝加哥|纽约|波特兰|United States|USA|\bUS\b|\bLA\b|\bLAX\b|\bSJC\b|\bSEA\b|\bDFW\b|\bORD\b|\bJFK\b|\bEWR\b|\bSFO\b|\bPHX\b)/i },
          { code: 'KR', flag: '🇰🇷', regex: /(韩国|首尔|Korea|\bKR\b|KOR|Seoul|\bICN\b)/i },
          { code: 'GB', flag: '🇬🇧', regex: /(英国|伦敦|United Kingdom|\bUK\b|London|\bLHR\b|\bGB\b)/i },
          { code: 'DE', flag: '🇩🇪', regex: /(德国|法兰克福|Germany|\bDE\b|Frankfurt|\bFRA\b)/i },
          { code: 'FR', flag: '🇫🇷', regex: /(法国|巴黎|France|\bFR\b|Paris|\bCDG\b)/i },
          { code: 'CA', flag: '🇨🇦', regex: /(加拿大|温哥华|多伦多|Canada|\bCA\b|Vancouver|Toronto|\bYVR\b|\bYYZ\b)/i },
          { code: 'AU', flag: '🇦🇺', regex: /(澳大利亚|澳洲|悉尼|墨尔本|Australia|\bAU\b|Sydney|Melbourne|\bSYD\b|\bMEL\b)/i },
          { code: 'RU', flag: '🇷🇺', regex: /(俄罗斯|莫斯科|Russia|\bRU\b|Moscow|\bSVO\b|\bDME\b)/i },
          // MY/IN/IT: uppercase ISO only (avoid English-word false positives)
          { code: 'IN', flag: '🇮🇳', regex: /(印度|孟买|India|Mumbai|\bBOM\b|\bDEL\b)/i, upperIso: /\bIN\b/ },
          { code: 'TH', flag: '🇹🇭', regex: /(泰国|曼谷|Thailand|\bTH\b|Bangkok|\bBKK\b)/i },
          { code: 'VN', flag: '🇻🇳', regex: /(越南|河内|胡志明|Vietnam|\bVN\b|Hanoi|\bSGN\b)/i },
          { code: 'MY', flag: '🇲🇾', regex: /(马来西亚|大马|吉隆坡|Malaysia|Kuala Lumpur|\bKUL\b)/i, upperIso: /\bMY\b/ },
          { code: 'PH', flag: '🇵🇭', regex: /(菲律宾|马尼拉|Philippines|\bPH\b|Manila|\bMNL\b)/i },
          { code: 'TR', flag: '🇹🇷', regex: /(土耳其|伊斯坦布尔|Turkey|\bTR\b|Istanbul|\bIST\b)/i },
          { code: 'AR', flag: '🇦🇷', regex: /(阿根廷|布宜诺斯艾利斯|Argentina|\bAR\b|Buenos Aires|\bEZE\b)/i },
          { code: 'BR', flag: '🇧🇷', regex: /(巴西|圣保罗|Brazil|\bBR\b|Sao Paulo|\bGRU\b)/i },
          { code: 'NL', flag: '🇳🇱', regex: /(荷兰|阿姆斯特丹|Netherlands|\bNL\b|Amsterdam|\bAMS\b)/i },
          { code: 'CH', flag: '🇨🇭', regex: /(瑞士|苏黎世|Switzerland|\bCH\b|Zurich|\bZRH\b)/i },
          { code: 'SE', flag: '🇸🇪', regex: /(瑞典|斯德哥尔摩|Sweden|\bSE\b|Stockholm|\bARN\b)/i },
          { code: 'IT', flag: '🇮🇹', regex: /(意大利|米兰|罗马|Italy|Milan|Rome|\bMXP\b|\bFCO\b)/i, upperIso: /\bIT\b/ },
          { code: 'ES', flag: '🇪🇸', regex: /(西班牙|马德里|Spain|\bES\b|Madrid|\bMAD\b)/i },
          { code: 'AE', flag: '🇦🇪', regex: /(阿联酋|迪拜|\bUAE\b|Dubai|\bDXB\b)/i }
        ];
        const PROVIDER_NAME_MARKERS = [
          'raksmart', 'bandwagon', 'bwh', 'vultr', 'linode', 'digitalocean',
          'hetzner', 'contabo', 'cloudflare', 'amazonaws', 'aliyun', 'alibabacloud',
          'tencent', 'oraclecloud', '搬瓦工'
        ];

        const ANY_FLAG_EMOJI_REGEX = /[\uD83C][\uDDE6-\uDDFF][\uD83C][\uDDE6-\uDDFF]/g;

        const looksLikeProviderBrand = (text) => {
          const lower = String(text || '').toLowerCase();
          return PROVIDER_NAME_MARKERS.some((marker) => lower.includes(marker));
        };

        const matchRegionFlag = (text) => {
          if (!text) return null;
          for (const reg of REGION_FLAGS_DICT) {
            if (reg.regex.test(text) || (reg.upperIso && reg.upperIso.test(text))) {
              return reg.flag;
            }
          }
          return null;
        };

        const previewRenamedResult = computed(() => {
          let name = (testSampleNodeName.value || '').trim();
          let server = (testSampleServerHost.value || '').trim();
          if (!name) return '';

          if (config.value.enableCleanAdAndRate !== false) {
            // Mirror Rust TRAFFIC_SUFFIX / AD_MULTIPLIER / DOMAIN_PROMO cleaning loosely for live preview.
            name = name.replace(/-\d+(?:\.\d+)?\s*(?:KB|MB|GB|TB|PB|K|M|G|T)(?:-∞)?/gi, '');
            name = name.replace(/(?:\([0-9.]+x\)|\[[0-9.]+倍率?\]|-[0-9.]+x|\b[0-9.]+x\b)/gi, '');
            name = name.replace(/(?:https?:\/\/)?(?:www\.)?[a-zA-Z0-9-]+\.(?:com|xyz|net|org|top|vip|club|me|cc|io|cn|site|info|link|icu)(?:\/[^\s]*)?/gi, '');
            name = name.replace(/\s+/g, ' ').trim();
          }

          if (Array.isArray(config.value.customRenameRules)) {
            for (const rule of config.value.customRenameRules) {
              if (!rule || rule.enabled === false || !rule.search) continue;
              try {
                if (rule.isRegex) {
                  const re = new RegExp(rule.search, rule.flags || 'g');
                  name = name.replace(re, rule.replace || '');
                } else {
                  name = name.replaceAll(rule.search, rule.replace || '');
                }
              } catch {}
            }
            name = name.replace(/\s+/g, ' ').trim();
          }

          if (config.value.enableAutoFlags !== false) {
            let matchedFlag = null;

            // Existing flag emoji wins (same as Rust detect order after default_region).
            for (const reg of REGION_FLAGS_DICT) {
              if (name.includes(reg.flag)) {
                matchedFlag = reg.flag;
                break;
              }
            }

            // Name keywords (skip provider brands)
            if (!matchedFlag && !looksLikeProviderBrand(name)) {
              matchedFlag = matchRegionFlag(name);
            }

            // Server hostname keywords (skip provider brands)
            if (!matchedFlag && server && !looksLikeProviderBrand(server)) {
              matchedFlag = matchRegionFlag(server);
            }

            // Offline GeoIP is server-side (MMDB). Live preview does not invent
            // crude IP-prefix countries; unmatched nodes belong in 🌐 未识别.
            if (!matchedFlag && config.value.enableGeoIpLookup !== false && server) {
              // Keep name flagless in preview; aggregation still places them in 未识别 group.
              matchedFlag = null;
            }

            if (matchedFlag) {
              name = name.replace(ANY_FLAG_EMOJI_REGEX, '').trim();
              name = `${matchedFlag} ${name}`;
            }
          }

          return name;
        });

        const markDirty = () => {
          isDirty.value = true;
          scheduleRulePreviewRefresh();
        };

        const toast = ref({ show: false, message: '', type: 'success' });
        const showToast = (message, type = 'success') => {
          toast.value = { show: true, message, type };
          setTimeout(() => { toast.value.show = false; }, 3200);
        };

        const hostWithoutPort = computed(() => {
          return window.location.hostname;
        });

        const publicOrigin = computed(() => {
          const custom = systemSettings.value.customDomain;
          if (custom && custom.trim()) {
            let clean = custom.trim().replace(/\/+$/, '');
            if (!clean.startsWith('http://') && !clean.startsWith('https://')) {
              clean = 'https://' + clean;
            }
            return clean;
          }
          return window.location.origin;
        });

        const applySavedDomainToForm = (customDomain) => {
          const parsed = parseStoredCustomDomain(customDomain);
          domainScheme.value = parsed.scheme;
          domainHost.value = parsed.host;
          domainPort.value = parsed.port;
        };

        const pendingCustomDomain = computed(() =>
          buildCustomDomainFromFields(domainScheme.value, domainHost.value, domainPort.value)
        );

        const publicOriginPreview = computed(() => {
          const pending = pendingCustomDomain.value;
          if (pending) return pending;
          if (systemSettings.value.customDomain) return publicOrigin.value;
          const locPort = window.location.port || (window.location.protocol === 'https:' ? '443' : '80');
          const host = hostWithoutPort.value || '您的服务器IP';
          return locPort && locPort !== '80' && locPort !== '443'
            ? `http://${host}:${locPort}`
            : `http://${host}`;
        });

        const defaultDirectSubPreview = computed(() => {
          const host = hostWithoutPort.value || '38.47.112.79';
          const locPort = window.location.port || '3000';
          return `http://${host}:${locPort}/api/sub?token=...`;
        });

        const boundLinkPreviewLabel = computed(() => {
          const sample = pendingCustomDomain.value || systemSettings.value.customDomain;
          if (!sample) return '绑定后全局直链（保存后生效）';
          const parsed = parseStoredCustomDomain(sample);
          if (parsed.scheme === 'https' && !isNonStandardPublicEndpoint('https', parsed.port)) {
            return '绑定后全局直链 (HTTPS · 标准域名，无端口)';
          }
          if (parsed.scheme === 'http' && parsed.port) {
            return `绑定后全局直链 (HTTP · :${parsed.port})`;
          }
          if (parsed.scheme === 'https' && parsed.port) {
            return `绑定后全局直链 (HTTPS · :${parsed.port})`;
          }
          return `绑定后全局直链 (${parsed.scheme.toUpperCase()})`;
        });

        const savedDomainUsesNonStandardPort = computed(() => {
          const saved = systemSettings.value.customDomain;
          if (!saved) return false;
          const parsed = parseStoredCustomDomain(saved);
          return isNonStandardPublicEndpoint(parsed.scheme, parsed.port);
        });

        const scrollToDomainGuide = (tab = 'caddy') => {
          domainGuideTab.value = tab;
          nextTick(() => {
            const el = document.getElementById('domain-reverse-proxy-guide');
            if (el) el.scrollIntoView({ behavior: 'smooth', block: 'start' });
          });
        };

        const applyStandardHttpsBinding = () => {
          const parsed = parseStoredCustomDomain(systemSettings.value.customDomain);
          domainScheme.value = 'https';
          domainHost.value = parsed.host || domainHostForReverseProxy(domainHost.value);
          domainPort.value = '';
          showToast('已填入标准 HTTPS 域名（无端口）。请确认反向代理已就绪后点击「保存并全局应用」。');
        };

        const smartSubUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/sub?token=${config.value.subscriptionToken}`;
        });

        const subscriptionUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/rules.js?token=${config.value.subscriptionToken}`;
        });

        const clashYamlUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/clash.yaml?token=${config.value.subscriptionToken}`;
        });

        const base64Url = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/base64?token=${config.value.subscriptionToken}`;
        });

        const shadowrocketConfigUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/shadowrocket.yaml?token=${config.value.subscriptionToken}`;
        });

        const singBoxUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/sing-box.json?token=${config.value.subscriptionToken}`;
        });

        const surgeListUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/surge.list?token=${config.value.subscriptionToken}`;
        });

        const surgeConfUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/surge.conf?token=${config.value.subscriptionToken}`;
        });

        // Back-compat alias used by older UI bindings
        const surgeUrl = surgeConfUrl;

        const detectClientTargetLocal = (ua) => {
          const u = (ua || '').toLowerCase();
          if (/sing-box|singbox|\bsfa\b|\bsfi\b|\bsfm\b/.test(u)) return 'singbox';
          if (u.includes('surge')) return 'surge';
          if (/quantumult|quanx/.test(u)) return 'quanx';
          if (/shadowrocket|v2rayn|v2rayng|nekobox|karing/.test(u)) return 'base64';
          return 'clash';
        };

        const describeClientTargetLocal = (target) => {
          const map = {
            singbox: 'Sing-Box JSON（场景分流 + 地区 url-test）',
            surge: 'Surge 完整配置（策略组 + 规则）',
            'surge-list': 'Surge Proxy List（仅节点列表）',
            shadowrocket: 'Shadowrocket YAML（远程 RULE-SET + 降级提示）',
            base64: 'Base64 节点列表',
            quanx: 'Quantumult X',
            clash: 'Clash / Mihomo YAML',
          };
          return map[target] || map.clash;
        };

        const uaSniffPreview = computed(() => {
          const target = detectClientTargetLocal(typeof navigator !== 'undefined' ? navigator.userAgent : '');
          return { target, label: describeClientTargetLocal(target) };
        });

        const forcedTargetLinks = computed(() => {
          const origin = publicOrigin.value;
          const token = config.value.subscriptionToken;
          const base = `${origin}/api/sub?token=${token}`;
          return [
            { target: 'clash', short: 'Clash', label: 'Clash YAML', url: `${base}&target=clash` },
            { target: 'singbox', short: 'Sing-Box', label: 'Sing-Box JSON', url: `${base}&target=singbox` },
            { target: 'surge', short: 'Surge', label: 'Surge 完整配置', url: `${base}&target=surge` },
            { target: 'shadowrocket', short: '小火箭', label: 'Shadowrocket YAML', url: `${base}&target=shadowrocket` },
            { target: 'base64', short: 'Base64', label: 'Base64 节点列表', url: `${base}&target=base64` },
          ];
        });

        const isTokenExpired = computed(() => {
          if (!config.value.tokenExpiresAt) return false;
          return Date.now() > new Date(config.value.tokenExpiresAt).getTime();
        });

        // 汇总流量统计
        const totalTrafficStats = computed(() => {
          let uploadAll = 0;
          let downloadAll = 0;
          let cappedUpload = 0;
          let cappedDownload = 0;
          let total = 0;
          let earliestExpire = null;
          let totalNodes = 0;
          let missingUserInfoCount = 0;
          const missingUserInfoNames = [];
          const subs = config.value.subscriptions || [];

          subs.forEach(s => {
            if (s.enabled === false) return;
            totalNodes += (s.nodesCount || 0);
            if (!s.userInfo) {
              missingUserInfoCount += 1;
              if (missingUserInfoNames.length < 6) {
                missingUserInfoNames.push(s.name || '未命名订阅');
              }
              let expMs = null;
              if (s.customExpire) {
                expMs = new Date(s.customExpire + 'T23:59:59').getTime();
              }
              if (expMs && expMs > 0 && (!earliestExpire || expMs < earliestExpire)) {
                earliestExpire = expMs;
              }
              return;
            }
            const up = s.userInfo.upload || 0;
            const down = s.userInfo.download || 0;
            uploadAll += up;
            downloadAll += down;
            const cap = s.userInfo.total || 0;
            if (cap > 0) {
              cappedUpload += up;
              cappedDownload += down;
              total += cap;
            }
            let expMs = null;
            if (s.customExpire) {
              expMs = new Date(s.customExpire + 'T23:59:59').getTime();
            } else if (s.userInfo.expire && s.userInfo.expire > 0) {
              expMs = s.userInfo.expire;
            }
            if (expMs && expMs > 0 && (!earliestExpire || expMs < earliestExpire)) {
              earliestExpire = expMs;
            }
          });

          const used = cappedUpload + cappedDownload;
          const remaining = total > 0 ? Math.max(0, total - used) : 0;
          const percentUsed = total > 0 ? Math.min(100, Math.round((used / total) * 100)) : 0;

          return {
            upload: uploadAll,
            download: downloadAll,
            used,
            total,
            remaining,
            percentUsed,
            earliestExpire,
            totalNodes,
            missingUserInfoCount,
            missingUserInfoNames,
            hasCappedTraffic: total > 0
          };
        });

        const getSubExpireInfo = (sub) => {
          if (sub.customExpire) {
            const expMs = new Date(sub.customExpire + 'T23:59:59').getTime();
            return {
              text: calcDaysLeft(expMs),
              date: sub.customExpire + ' (自定义)',
              isPermanent: false
            };
          }
          if (sub.userInfo && sub.userInfo.expire && sub.userInfo.expire > 0) {
            const expMs = sub.userInfo.expire;
            return {
              text: calcDaysLeft(expMs),
              date: formatDate(new Date(expMs).toISOString()),
              isPermanent: false
            };
          }
          return {
            text: '永久有效',
            date: '无到期限制',
            isPermanent: true
          };
        };

        const formatBytes = (bytes) => {
          if (!bytes || bytes === 0) return '0 B';
          const k = 1024;
          const sizes = ['B', 'KB', 'MB', 'GB', 'TB', 'PB'];
          const i = Math.floor(Math.log(bytes) / Math.log(k));
          return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
        };

        const formatDate = (isoStr) => {
          if (!isoStr) return '';
          try {
            const d = new Date(isoStr);
            return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
          } catch { return isoStr; }
        };

        const formatFullTime = (isoStr) => {
          if (!isoStr) return '';
          try {
            return new Date(isoStr).toLocaleString('zh-CN', { timeZone: 'Asia/Shanghai' });
          } catch { return isoStr; }
        };

        const calcDaysLeft = (timestamp) => {
          if (!timestamp) return '';
          const diff = timestamp - Date.now();
          if (diff <= 0) return '⚠️ 已过期';
          const days = Math.ceil(diff / (1000 * 60 * 60 * 24));
          return `剩余 ${days} 天`;
        };

        const formatBanCountdown = (isoStr) => {
          if (!isoStr) return '永久禁用';
          try {
            const target = new Date(isoStr).getTime();
            const now = Date.now();
            const diff = target - now;
            if (diff <= 0) return '即将自动解禁';
            const minutes = Math.floor(diff / 60000);
            if (minutes < 60) return `剩 ${minutes} 分钟`;
            const hours = Math.floor(minutes / 60);
            const remMinutes = minutes % 60;
            if (hours < 24) return `剩 ${hours}时${remMinutes}分`;
            const days = Math.floor(hours / 24);
            const remHours = hours % 24;
            return `剩 ${days}天${remHours}时`;
          } catch { return '禁用中'; }
        };

        const calculatedBanUntilPreview = computed(() => {
          if (banDurationType.value === 'permanent') return '永久禁用 (直到管理员手动解禁)';
          if (banDurationType.value === 'custom') {
            if (!banCustomUntil.value) return '请在下方选择具体解禁时间';
            const d = new Date(banCustomUntil.value);
            if (isNaN(d.getTime())) return '无效时间格式';
            return d.toLocaleString('zh-CN', { timeZone: 'Asia/Shanghai' });
          }
          const minutesMap = {
            '10m': 10,
            '1h': 60,
            '24h': 1440,
            '7d': 10080,
            '30d': 43200
          };
          const mins = minutesMap[banDurationType.value] || 60;
          const target = new Date(Date.now() + mins * 60 * 1000);
          return target.toLocaleString('zh-CN', { timeZone: 'Asia/Shanghai' });
        });

        const rulesJsUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/rules.js?token=${config.value.subscriptionToken}`;
        });

        const copyTextToClipboard = (text, successMsg) => {
          if (!text) {
            return showToast('复制内容为空', 'error');
          }
          if (navigator.clipboard && window.isSecureContext) {
            navigator.clipboard.writeText(text).then(() => {
              showToast(successMsg || '复制成功！');
            }).catch(() => {
              fallbackCopy(text, successMsg);
            });
          } else {
            fallbackCopy(text, successMsg);
          }
        };

        const fallbackCopy = (text, successMsg) => {
          try {
            const textArea = document.createElement('textarea');
            textArea.value = text;
            textArea.style.position = 'fixed';
            textArea.style.top = '-9999px';
            textArea.style.left = '-9999px';
            textArea.style.opacity = '0';
            document.body.appendChild(textArea);
            textArea.focus();
            textArea.select();
            const successful = document.execCommand('copy');
            document.body.removeChild(textArea);
            if (successful) {
              showToast(successMsg || '复制成功！');
            } else {
              prompt('您的浏览器限制了自动复制，请手动复制以下完整链接：', text);
            }
          } catch (err) {
            prompt('您的浏览器限制了自动复制，请手动复制以下完整链接：', text);
          }
        };

        const copyRulesJsUrl = () => {
          copyTextToClipboard(rulesJsUrl.value, '⚡ 纯规则分流 / JS 覆写脚本直链已复制！');
        };

        const copySmartSubUrl = () => {
          copyTextToClipboard(smartSubUrl.value, '🤖 智能自适应直链已复制！(全客户端通用)');
        };

        const copyUrl = () => {
          copyTextToClipboard(subscriptionUrl.value, '⚡ JS 预处理覆写直链已复制！');
        };

        const copyClashUrl = () => {
          copyTextToClipboard(clashYamlUrl.value, '🌟 完整 Clash YAML 聚合直链已复制！');
        };

        const copyBase64Url = () => {
          copyTextToClipboard(base64Url.value, '🔗 Base64 单节点订阅链接已复制 (小火箭 / V2Ray 通用)！');
        };

        const copyShadowrocketConfigUrl = () => {
          copyTextToClipboard(shadowrocketConfigUrl.value, '🚀 小火箭地区优选配置链接已复制！');
        };

        const copySingBoxUrl = () => {
          copyTextToClipboard(singBoxUrl.value, '📦 Sing-Box JSON 订阅直链已复制！');
        };

        const copySurgeUrl = () => {
          copyTextToClipboard(surgeConfUrl.value, '⚡ Surge 完整配置直链已复制！');
        };

        const copySurgeConfUrl = () => {
          copyTextToClipboard(surgeConfUrl.value, '⚡ Surge 完整 .conf 直链已复制！');
        };

        const copySurgeListUrl = () => {
          copyTextToClipboard(surgeListUrl.value, '⚡ Surge Proxy List 直链已复制！');
        };

        const copyForcedTargetUrl = (target, label) => {
          const item = forcedTargetLinks.value.find((x) => x.target === target);
          if (!item) return;
          copyTextToClipboard(item.url, `已复制强制 ${label || target} 直链（target=${target}）`);
        };

        const copyCode = (code) => {
          const target = (typeof code === 'string' && code) ? code : (editorInstance ? editorInstance.getValue() : '');
          copyTextToClipboard(target, '源码/配置已复制到剪贴板！');
        };

        // Universal SubConverter 订阅转换计算属性与操作
        const generatedConvertApiUrl = computed(() => {
          if (!converterForm.value.url.trim()) return '';
          const origin = publicOrigin.value || window.location.origin;
          const params = new URLSearchParams();
          params.set('url', converterForm.value.url.trim());
          const subToken = config.value && config.value.subscriptionToken;
          if (subToken && subToken !== 'local_offline_token') params.set('token', subToken);
          if (converterForm.value.target) params.set('target', converterForm.value.target);
          if (!converterForm.value.emoji) params.set('emoji', 'false');
          if (!converterForm.value.udp) params.set('udp', 'false');
          if (converterForm.value.skipCertVerify) params.set('skip_cert_verify', 'true');
          if (converterForm.value.include && converterForm.value.include.trim()) params.set('include', converterForm.value.include.trim());
          if (converterForm.value.exclude && converterForm.value.exclude.trim()) params.set('exclude', converterForm.value.exclude.trim());
          return `${origin}/api/convert?${params.toString()}`;
        });

        const loadCurrentAggregatedIntoConverter = () => {
          if (!config.value || !config.value.subscriptions || config.value.subscriptions.length === 0) {
            return showToast('当前暂无保存的订阅源', 'warning');
          }
          const activeUrls = config.value.subscriptions
            .filter(s => s.enabled !== false && s.url && s.url.trim())
            .map(s => s.url.trim());
          if (activeUrls.length === 0) {
            return showToast('当前没有已启用的订阅源', 'warning');
          }
          converterForm.value.url = activeUrls.join('\n');
          showToast(`已载入当前 ${activeUrls.length} 个已启用订阅源！点击「立即生成转换订阅」即可转换`);
        };

        const executeConversion = async () => {
          if (!converterForm.value.url.trim()) {
            return showToast('请输入源订阅链接或节点内容', 'error');
          }
          converting.value = true;
          convertResult.value = null;
          try {
            const reqHeaders = { 'Content-Type': 'application/json' };
            if (token.value) {
              reqHeaders['Authorization'] = `Bearer ${token.value}`;
            }
            const res = await fetch('/api/convert/preview', {
              method: 'POST',
              headers: reqHeaders,
              body: JSON.stringify({
                url: converterForm.value.url,
                target: converterForm.value.target,
                emoji: converterForm.value.emoji,
                udp: converterForm.value.udp,
                skip_cert_verify: converterForm.value.skipCertVerify,
                include: converterForm.value.include,
                exclude: converterForm.value.exclude,
                template: converterForm.value.template
              })
            });
            const data = await res.json();
            if (res.ok) {
              convertResult.value = data;
              showToast(`🎉 转换成功！共解析出 ${data.nodesCount} 个有效代理节点`);
            } else {
              showToast(data.error || '转换失败，请检查输入格式', 'error');
            }
          } catch (e) {
            showToast('网络错误，转换请求失败', 'error');
          } finally {
            converting.value = false;
          }
        };

        const importConvertedClient = (clientType) => {
          const subUrl = generatedConvertApiUrl.value;
          if (!subUrl) return showToast('请先生成转换订阅', 'error');
          const encoded = encodeURIComponent(subUrl);
          let link = '';
          switch (clientType) {
            case 'clash':
              link = `clash://install-config?url=${encoded}&name=SubHub-Converted`;
              break;
            case 'shadowrocket':
              link = `sub://${btoa(subUrl)}#SubHub-Converted`;
              break;
            case 'singbox':
              link = `sing-box://import-remote-profile?url=${encoded}#SubHub-Converted`;
              break;
            case 'surge':
              link = `surge:///install-config?url=${encoded}`;
              break;
            case 'quanx':
              link = `quantumult-x:///update-configuration?remote-resource=${encoded}`;
              break;
            default:
              link = subUrl;
          }
          window.location.href = link;
          showToast(`正在唤起 ${clientType.toUpperCase()} 客户端导入...`);
        };

        const downloadConvertedConfig = () => {
          if (!convertResult.value || !convertResult.value.content) return;
          const target = converterForm.value.target || 'clash';
          let ext = 'yaml';
          let mime = 'text/yaml';
          if (target.includes('singbox')) { ext = 'json'; mime = 'application/json'; }
          else if (target === 'surge' || target === 'loon') { ext = 'conf'; mime = 'text/plain'; }
          else if (target === 'quanx') { ext = 'conf'; mime = 'text/plain'; }
          else if (target === 'base64' || target === 'raw') { ext = 'txt'; mime = 'text/plain'; }

          const blob = new Blob([convertResult.value.content], { type: mime });
          const url = URL.createObjectURL(blob);
          const a = document.createElement('a');
          a.href = url;
          a.download = `SubHub-Converted-${target}.${ext}`;
          a.click();
          URL.revokeObjectURL(url);
          showToast('配置文件已开始下载！');
        };

        // 订阅源管理
        const openAddSubModal = () => {
          subForm.value = {
            id: '',
            name: '',
            url: '',
            prefix: '',
            defaultRegion: '',
            customExpire: '',
            enabled: true,
            autoRefreshInterval: 60
          };
          subTestResult.value = null;
          showSubModal.value = true;
        };

        const openEditSubModal = (sub) => {
          subForm.value = {
            ...sub,
            enabled: sub.enabled !== false,
            defaultRegion: sub.defaultRegion || '',
            customExpire: sub.customExpire || '',
            autoRefreshInterval: sub.autoRefreshInterval !== undefined ? sub.autoRefreshInterval : 60
          };
          subTestResult.value = null;
          showSubModal.value = true;
        };

        const setExpirePreset = (months) => {
          const d = new Date();
          d.setMonth(d.getMonth() + months);
          const yyyy = d.getFullYear();
          const mm = String(d.getMonth() + 1).padStart(2, '0');
          const dd = String(d.getDate()).padStart(2, '0');
          subForm.value.customExpire = `${yyyy}-${mm}-${dd}`;
        };

        const testSubLink = async () => {
          if (!subForm.value.url) return showToast('请输入订阅 URL', 'error');
          subtTesting.value = true;
          subTestResult.value = null;
          try {
            const res = await fetch('/api/subscriptions/test', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({
                url: subForm.value.url,
                prefix: subForm.value.prefix,
                defaultRegion: subForm.value.defaultRegion
              })
            });
            const data = await res.json();
            if (res.ok) {
              subTestResult.value = data;
              
              // 自动识别到期时间：若上游返回了有效 expire，自动填入日期选择框
              if (data.userInfo && data.userInfo.expire) {
                const expDate = new Date(data.userInfo.expire);
                if (!isNaN(expDate.getTime()) && expDate.getFullYear() > 2020) {
                  const yyyy = expDate.getFullYear();
                  const mm = String(expDate.getMonth() + 1).padStart(2, '0');
                  const dd = String(expDate.getDate()).padStart(2, '0');
                  subForm.value.customExpire = `${yyyy}-${mm}-${dd}`;
                  showToast(`🎉 成功解析 ${data.nodesCount} 个节点，已自动识别到期时间：${yyyy}-${mm}-${dd}`);
                } else {
                  showToast(`成功解析出 ${data.nodesCount} 个节点！`);
                }
              } else {
                showToast(`成功解析出 ${data.nodesCount} 个节点！${data.userInfo ? '（上游无过期限制，默认永久）' : ''}`);
              }

              // 自动识别订阅名称
              if (!subForm.value.name) {
                if (data.sourceType && data.sourceType !== '未知源') {
                  subForm.value.name = data.sourceType;
                } else if (data.sampleNodes && data.sampleNodes.length > 0) {
                  const first = data.sampleNodes[0].original || data.sampleNodes[0].formatted || '';
                  subForm.value.name = first.split(/[\s_.-]/)[0] || '我的节点订阅';
                }
              }
            } else {
              showToast(data.error || '测试失败', 'error');
            }
          } catch (e) {
            showToast('网络错误，测试失败', 'error');
          } finally {
            subtTesting.value = false;
          }
        };

        const testSingleSub = async (sub) => {
          showToast(`正在刷新【${sub.name}】...`);
          try {
            const res = await fetch('/api/subscriptions/refresh', {
              method: 'POST',
              headers: { 'Authorization': `Bearer ${token.value}`, 'Content-Type': 'application/json' },
              body: JSON.stringify({ subscriptionId: sub.id })
            });
            const data = await res.json();
            if (res.ok) {
              config.value.subscriptions = data.subscriptions;
              const target = (data.subscriptions || []).find(s => s.id === sub.id || s.url === sub.url);
              if (target && target.status === 'error') {
                showToast(`【${sub.name}】同步失败: ${target.error || '上游响应异常'}`, 'error');
              } else {
                showToast(`【${sub.name}】同步成功，获取到 ${target?.nodesCount || 0} 个节点！`);
              }
            }
          } catch {
            showToast('刷新失败', 'error');
          }
        };

        const saveSubForm = async () => {
          if (!config.value.subscriptions) config.value.subscriptions = [];
          const editingExisting = !!subForm.value.id;

          if (subForm.value.id) {
            // Update
            const idx = config.value.subscriptions.findIndex(s => s.id === subForm.value.id);
            if (idx !== -1) {
              config.value.subscriptions[idx] = {
                ...config.value.subscriptions[idx],
                name: subForm.value.name,
                url: subForm.value.url,
                prefix: subForm.value.prefix,
                defaultRegion: subForm.value.defaultRegion || '',
                customExpire: subForm.value.customExpire || '',
                enabled: subForm.value.enabled,
                autoRefreshInterval: subForm.value.autoRefreshInterval !== undefined ? subForm.value.autoRefreshInterval : 60,
                sourceType: subTestResult.value?.sourceType || config.value.subscriptions[idx].sourceType || '',
                status: subTestResult.value ? (subTestResult.value.nodesCount > 0 ? 'online' : 'error') : config.value.subscriptions[idx].status,
                error: subTestResult.value?.error || null
              };
              if (subTestResult.value?.nodesCount !== undefined) {
                config.value.subscriptions[idx].nodesCount = subTestResult.value.nodesCount;
              }
              if (subTestResult.value?.userInfo) {
                config.value.subscriptions[idx].userInfo = subTestResult.value.userInfo;
              }
            }
          } else {
            // Create
            const newSub = {
              id: 'sub_' + Date.now().toString(36),
              name: subForm.value.name,
              url: subForm.value.url,
              prefix: subForm.value.prefix,
              defaultRegion: subForm.value.defaultRegion || '',
              customExpire: subForm.value.customExpire || '',
              enabled: subForm.value.enabled !== false,
              autoRefreshInterval: subForm.value.autoRefreshInterval !== undefined ? subForm.value.autoRefreshInterval : 60,
              nodesCount: subTestResult.value?.nodesCount || 0,
              userInfo: subTestResult.value?.userInfo || null,
              sourceType: subTestResult.value?.sourceType || '',
              updatedAt: new Date().toISOString(),
              status: subTestResult.value ? (subTestResult.value.nodesCount > 0 ? 'online' : 'error') : 'online',
              error: subTestResult.value?.error || null
            };
            config.value.subscriptions.push(newSub);
          }

          showSubModal.value = false;
          savePreviewValidationCache.value = null;
          markDirty();
          showToast(
            editingExisting
              ? '已更新订阅；点「保存」或「保存发布」后写入，预览「本次修改」可确认变更'
              : '已添加订阅；点「保存」或「保存发布」后写入，预览「本次修改」可确认变更'
          );
        };

        const deleteSub = async (id) => {
          const sub = (config.value.subscriptions || []).find(item => item.id === id);
          const ok = await askConfirm({
            title: '删除订阅',
            body: `删除「${sub?.name || '这个订阅'}」后，它的节点不会再出现在生成结果里。点「保存」或「保存发布」后才会写入并发布。`,
            confirmLabel: '删除'
          });
          if (!ok) return;
          config.value.subscriptions = config.value.subscriptions.filter(s => s.id !== id);
          savePreviewValidationCache.value = null;
          markDirty();
          showToast('已移除该订阅；保存发布前可在「保存」预览的「本次修改」中确认');
        };

        const toggleSubEnabled = async (sub) => {
          const ok = await saveConfig(true);
          if (ok) {
            showToast(`已${sub.enabled ? '启用' : '停用'}订阅【${sub.name}】并保存`);
          }
        };

        const refreshAllSubs = async () => {
          if (isLocalWorkspace.value) {
            showToast('本机模式不会把订阅链接发给服务器。流量和到期用的是浏览器里已经保存的记录。', 'warning');
            return;
          }
          refreshingSubs.value = true;
          try {
            const res = await fetch('/api/subscriptions/refresh', {
              method: 'POST',
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            const data = await res.json();
            if (res.ok) {
              config.value.subscriptions = data.subscriptions;
              await loadSubscriptionRefreshStatuses();
              if (data.failedCount > 0) {
                showToast(`刷新完成：${data.refreshedCount} 个成功，${data.failedCount} 个失败`, 'warning');
              } else {
                showToast(`全部上游订阅已成功同步：${data.refreshedCount} 个`);
              }
            } else {
              showToast(data.error || '同步失败', 'error');
            }
          } catch {
            showToast('网络错误，同步失败', 'error');
          } finally {
            refreshingSubs.value = false;
          }
        };

        const getLocalStorageKey = () => {
          if (currentUser.value.isGuest) return 'subhub_guest_local_config';
          return `subhub_local_config_${currentUser.value.username || 'default'}`;
        };

        // 免登录进入纯本地离线工作台
        const enterGuestOfflineMode = async () => {
          isGuest.value = true;
          storageMode.value = 'local';
          localStorage.setItem('subhub_is_guest', 'true');
          localStorage.setItem('subhub_storage_mode', 'local');
          currentUser.value = { username: '本地离线访客', role: 'guest', isGuest: true };
          isLoggedIn.value = true;
          showToast('已进入本机工作台');
          await loadConfig();
        };

        const chooseStart = (choice) => {
          if (choice === 'cloud') {
            startChoice.value = 'cloud';
            localStorage.setItem('subhub_start_choice', 'cloud');
            if (systemSettings.value.allowRegistration === false) authMode.value = 'login';
            return;
          }
          localStorage.setItem('subhub_start_choice', choice);
          if (choice === 'convert') {
            enterGuestOfflineMode();
            activeTab.value = 'converter';
            return;
          }
          enterGuestOfflineMode();
          activeTab.value = 'subs';
        };

        const resetStartChoice = () => {
          startChoice.value = '';
          localStorage.removeItem('subhub_start_choice');
        };

        // 登录
        const login = async () => {
          loading.value = true;
          try {
            const res = await fetch('/api/login', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ 
                username: usernameInput.value.trim(), 
                password: passwordInput.value 
              })
            });
            const data = await res.json();
            if (res.ok && data.success) {
              token.value = data.token;
              currentUser.value = { username: data.username, role: data.role, isGuest: false };
              isGuest.value = false;
              localStorage.removeItem('subhub_is_guest');
              localStorage.setItem('rule_hub_token', data.token);
              localStorage.setItem('rule_hub_user', JSON.stringify(currentUser.value));
              isLoggedIn.value = true;
              passwordInput.value = '';
              showToast(`欢迎回来，${data.username}！`);
              await loadConfig();
              if (data.role === 'admin') {
                loadAdminUsers();
                loadSystemSettings();
                await triggerAdminAutoUpdateCheck();
              }
            } else {
              showToast(data.error || '登录失败', 'error');
            }
          } catch (e) {
            showToast('登录网络请求失败', 'error');
          } finally {
            loading.value = false;
          }
        };

        // 用户自主注册
        const register = async () => {
          if (!usernameInput.value || !passwordInput.value) {
            return showToast('请输入用户名和密码', 'error');
          }
          if (passwordInput.value.length < 4) {
            return showToast('密码长度至少 4 位', 'error');
          }
          if (passwordInput.value !== registerPasswordConfirm.value) {
            return showToast('两次输入的密码不一致', 'error');
          }
          loading.value = true;
          try {
            const res = await fetch('/api/register', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ 
                username: usernameInput.value.trim(), 
                password: passwordInput.value 
              })
            });
            const data = await res.json();
            if (res.ok && data.success) {
              token.value = data.token;
              currentUser.value = { username: data.username, role: data.role, isGuest: false };
              isGuest.value = false;
              localStorage.removeItem('subhub_is_guest');
              localStorage.setItem('rule_hub_token', data.token);
              localStorage.setItem('rule_hub_user', JSON.stringify(currentUser.value));
              isLoggedIn.value = true;
              passwordInput.value = '';
              registerPasswordConfirm.value = '';
              showToast('🎉 注册成功！已为您分配专属独立空间！');
              await loadConfig();
              if (data.role === 'admin') {
                await triggerAdminAutoUpdateCheck();
              }
            } else {
              showToast(data.error || '注册失败', 'error');
            }
          } catch (e) {
            showToast('网络错误，注册请求失败', 'error');
          } finally {
            loading.value = false;
          }
        };

        // 登出 / 退出离线工作台
        const logout = async () => {
          if (!currentUser.value.isGuest && token.value) {
            try {
              await fetch('/api/logout', {
                method: 'POST',
                headers: { 'Authorization': `Bearer ${token.value}` }
              });
            } catch {}
          }
          token.value = '';
          localStorage.removeItem('rule_hub_token');
          localStorage.removeItem('rule_hub_user');
          localStorage.removeItem('subhub_is_guest');
          isGuest.value = false;
          currentUser.value = { username: '', role: 'user', isGuest: false };
          isLoggedIn.value = false;
          isDirty.value = false;
        };

        const switchAuthMode = (mode) => {
          authMode.value = mode;
          usernameInput.value = '';
          passwordInput.value = '';
          registerPasswordConfirm.value = '';
        };

        // 读取配置 (支持本地 LocalStorage 与云端 AES 加密无缝分支)
        const loadConfig = async () => {
          if (currentUser.value.isGuest || storageMode.value === 'local') {
            const key = getLocalStorageKey();
            const localRaw = localStorage.getItem(key);
            let parsed = {};
            if (localRaw) {
              try { parsed = JSON.parse(localRaw); } catch {}
            }
            config.value = {
              mode: 'gui',
              subscriptionToken: 'local_offline_token',
              tokenExpiresAt: null,
              fallbackRule: 'DIRECT',
              enableGeoSiteCn: true,
              enableGeoIpCn: true,
              enableSniffer: true,
              enableTcpConcurrent: true,
              enableNoResolve: true,
              enableUnifiedDelay: true,
              enableProcessStrict: true,
              customProxyGroupName: '',
              subscriptions: [],
              nameservers: ['223.5.5.5', '119.29.29.29'],
              fallbackDns: ['https://1.1.1.1/dns-query', 'https://8.8.8.8/dns-query'],
              proxyIps: [],
              proxyProcesses: [],
              proxyKeywords: [],
              proxyDomains: [],
              directIps: [],
              directProcesses: [],
              directKeywords: [],
              directDomains: [],
              fakeIpFilter: [],
              customScript: '',
              targetPlatforms: ['macos', 'windows', 'ios', 'android'],
              enableAutoPlatformDetect: true,
              scenarioAiPool: emptyScenarioPool(),
              scenarioMediaPool: emptyScenarioPool(),
              scenarioTelegramPool: emptyScenarioPool(),
              scenarioGamePool: emptyScenarioPool(),
              ...parsed,
              subscriptions: parsed.subscriptions || [],
              targetPlatforms: parsed.targetPlatforms || ['macos', 'windows', 'ios', 'android']
            };
            ['scenarioAiPool', 'scenarioMediaPool', 'scenarioTelegramPool', 'scenarioGamePool'].forEach(ensureScenarioPool);
            isLoggedIn.value = true;
            isDirty.value = false;
            await updateEditorContent();
            scheduleRulePreviewRefresh();
            commitSavedConfigBaseline();
            return;
          }

          // 云端托管模式
          try {
            const res = await fetch('/api/config', {
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            if (res.ok) {
              const data = await res.json();
              config.value = {
                mode: 'gui',
                subscriptionToken: '',
                tokenExpiresAt: null,
                fallbackRule: 'DIRECT',
                enableGeoSiteCn: true,
                enableGeoIpCn: true,
                enableSniffer: true,
                enableTcpConcurrent: true,
                enableNoResolve: true,
                enableUnifiedDelay: true,
                enableProcessStrict: true,
                customProxyGroupName: '',
                subscriptions: [],
                nameservers: ['223.5.5.5', '119.29.29.29'],
                fallbackDns: ['https://1.1.1.1/dns-query', 'https://8.8.8.8/dns-query'],
                proxyIps: [],
                proxyProcesses: [],
                proxyKeywords: [],
                proxyDomains: [],
                directIps: [],
                directProcesses: [],
                directKeywords: [],
                directDomains: [],
                fakeIpFilter: [],
                customScript: '',
                targetPlatforms: ['macos', 'windows', 'ios', 'android'],
                enableAutoPlatformDetect: true,
                scenarioAiPool: emptyScenarioPool(),
                scenarioMediaPool: emptyScenarioPool(),
                scenarioTelegramPool: emptyScenarioPool(),
                scenarioGamePool: emptyScenarioPool(),
                ...data,
                subscriptions: data.subscriptions || [],
                targetPlatforms: data.targetPlatforms || ['macos', 'windows', 'ios', 'android']
              };
              ['scenarioAiPool', 'scenarioMediaPool', 'scenarioTelegramPool', 'scenarioGamePool'].forEach(ensureScenarioPool);
              isLoggedIn.value = true;
              isDirty.value = false;
              if (config.value.tokenExpiresAt) {
                tokenExpiryInput.value = formatDate(config.value.tokenExpiresAt);
              } else {
                tokenExpiryInput.value = '';
              }
              await updateEditorContent();
              scheduleRulePreviewRefresh();
              commitSavedConfigBaseline();
            } else if (res.status === 401 || res.status === 403) {
              logout();
            }
          } catch (e) {
            console.warn('loadConfig network/abort note:', e);
          }
        };

        const restoreConfigHistory = async () => {
          try {
            const response = await fetch('/api/config/history', {
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            const data = await response.json();
            if (!response.ok || !data.success) throw new Error(data.error || '读取配置历史失败');
            if (!data.history || data.history.length === 0) {
              showToast('暂无可回滚的配置版本', 'warning');
              return;
            }
            const index = await askConfigHistoryPick({
              history: data.history,
              retention: data.retention
            });
            if (index === null) return;
            if (!Number.isInteger(index) || index < 0 || index >= data.history.length) {
              showToast('版本序号无效', 'error');
              return;
            }
            const okRestore = await askConfirm({
              title: '恢复历史配置',
              body: `确定恢复到 ${formatConfigHistorySavedAt(data.history[index].savedAt)}？当前配置会自动进入历史记录。`,
              confirmLabel: '恢复'
            });
            if (!okRestore) return;
            const restored = await fetch('/api/config/history/restore', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json', 'Authorization': `Bearer ${token.value}` },
              body: JSON.stringify({ savedAt: data.history[index].savedAt })
            });
            const result = await restored.json();
            if (!restored.ok || !result.success) throw new Error(result.error || '回滚失败');
            config.value = result.config;
            ['scenarioAiPool', 'scenarioMediaPool', 'scenarioTelegramPool', 'scenarioGamePool'].forEach(ensureScenarioPool);
            isDirty.value = false;
            await updateEditorContent();
            commitSavedConfigBaseline();
            showToast('配置已回滚并生效');
          } catch (error) {
            showToast(error.message || '配置回滚失败', 'error');
          }
        };

        // 放弃未保存修改并还原至上次保存的配置
        const discardUnsavedChanges = async () => {
          const okDiscard = await askConfirm({
            title: '放弃未保存修改',
            body: '确定放弃当前所有未保存的修改，还原至上次保存的设置吗？',
            confirmLabel: '放弃修改'
          });
          if (!okDiscard) return;
          await loadConfig();
          showToast('已成功还原至修改前设置！');
        };

        const formatDuplicateAudit = (audit) => {
          if (!audit) return '';
          const exact = audit.exactDuplicateCount || 0;
          const sameName = audit.sameNameDifferentConfigCount || 0;
          const sameEndpoint = audit.sameEndpointDifferentProtocolCount || 0;
          if (!exact && !sameName && !sameEndpoint) return '';
          const lines = (audit.examples || []).slice(0, 4).map(item => {
            const label = item.category === 'exact' ? '完全重复' : item.category === 'same-name' ? '同名不同配置' : '同服务器不同协议';
            return `${label}：${item.name}（${item.firstSource} → ${item.duplicateSource}）`;
          });
          const dedupeNote = !config.value.deduplicateNodes && exact ? ' 当前没开去重。' : '';
          return `重复 ${exact} 组完全相同，${sameName} 组同名不同配置，${sameEndpoint} 组同服务器不同协议。${lines.join(' ')}${dedupeNote}`;
        };

        const quotaAlertPercent = computed(() => {
          const n = Number(config.value.quotaAlertPercent);
          if (!Number.isFinite(n)) return 80;
          return Math.min(100, Math.max(50, Math.round(n)));
        });

        const expireAlertDays = computed(() => {
          const n = Number(config.value.expireAlertDays);
          if (!Number.isFinite(n)) return 7;
          return Math.min(60, Math.max(1, Math.round(n)));
        });

        const setQuotaAlert = (event) => {
          const n = Math.min(100, Math.max(50, Math.round(Number(event.target.value) || 80)));
          config.value.quotaAlertPercent = n;
          event.target.value = n;
          markDirty();
        };

        const setExpireAlert = (event) => {
          const n = Math.min(60, Math.max(1, Math.round(Number(event.target.value) || 7)));
          config.value.expireAlertDays = n;
          event.target.value = n;
          markDirty();
        };

        const dismissAlert = (key) => {
          dismissedAlerts.value = { ...dismissedAlerts.value, [key]: true };
        };

        const subscriptionExpireMs = (sub) => {
          if (sub.customExpire) {
            const ms = new Date(`${sub.customExpire}T23:59:59`).getTime();
            return Number.isFinite(ms) ? ms : null;
          }
          if (sub.userInfo && sub.userInfo.expire > 0) return sub.userInfo.expire;
          return null;
        };

        const trafficAlerts = computed(() => {
          const alerts = [];
          const dismissed = dismissedAlerts.value;
          for (const sub of config.value.subscriptions || []) {
            if (!sub || sub.enabled === false) continue;
            const info = sub.userInfo;
            if (info && info.total > 0) {
              const percent = Number(info.percentUsed);
              if (Number.isFinite(percent) && percent >= quotaAlertPercent.value) {
                const level = percent >= 95 ? 'critical' : 'warn';
                const key = `${sub.id}:quota:${Math.round(percent)}`;
                if (!dismissed[key]) {
                  alerts.push({
                    key,
                    level,
                    sub,
                    title: sub.name,
                    detail: percent >= 100
                      ? '流量已用完'
                      : `流量已用 ${percent}%，超过 ${quotaAlertPercent.value}% 提醒线`
                  });
                }
              }
            }
            const exp = subscriptionExpireMs(sub);
            if (exp) {
              const days = Math.ceil((exp - Date.now()) / 86400000);
              if (days <= expireAlertDays.value) {
                const key = `${sub.id}:expire:${days}`;
                if (!dismissed[key]) {
                  alerts.push({
                    key,
                    level: days <= 0 ? 'critical' : 'warn',
                    sub,
                    title: sub.name,
                    detail: days <= 0 ? '已经到期' : `还剩 ${days} 天，进入 ${expireAlertDays.value} 天提醒`
                  });
                }
              }
            }
          }
          alerts.sort((a, b) => (a.level === b.level ? 0 : a.level === 'critical' ? -1 : 1));
          return alerts;
        });

        const subHealthLine = (sub) => {
          const refresh = subscriptionRefreshStatuses.value[sub.id];
          const health = (healthResults.value?.subscriptionResults || []).find(
            item => item && (item.subscriptionId === sub.id || item.name === sub.name)
          );
          const refreshed = refresh?.lastRefreshAt || sub.updatedAt;
          const refreshText = refreshed ? `刷新 ${formatFullTime(refreshed)}` : '尚未刷新';
          const nextText = refresh?.nextRefreshAt ? formatFullTime(refresh.nextRefreshAt) : '';
          let stateText = '尚未测速';
          let tone = 'text-slate-500';
          if (health) {
            const alive = health.aliveCount || 0;
            const dead = health.deadCount || 0;
            const total = health.nodesCount || (alive + dead);
            if (health.status === 'error') {
              stateText = '抓取失败';
              tone = 'text-rose-300';
            } else if (health.status === 'stale') {
              stateText = `用的是上次缓存 · 存活 ${alive}/${total}`;
              tone = 'text-amber-300';
            } else if (dead > 0) {
              stateText = `存活 ${alive}/${total}，离线 ${dead}`;
              tone = 'text-amber-300';
            } else {
              stateText = `存活 ${alive}/${total}`;
              tone = 'text-emerald-300';
            }
          } else if (sub.status === 'error') {
            stateText = '上次抓取失败';
            tone = 'text-rose-300';
          } else if (refresh?.status === 'stale') {
            stateText = '用的是上次缓存';
            tone = 'text-amber-300';
          } else if (refresh?.status === 'failure') {
            stateText = '刷新失败';
            tone = 'text-rose-300';
          }
          return { refreshText, nextText, stateText, tone };
        };

        const duplicateScanNeedsCloud = computed(() => isLocalWorkspace.value);

        const rememberDuplicateAudit = (audit) => {
          if (audit && typeof audit === 'object') duplicateAudit.value = audit;
        };

        const duplicateAuditSummary = computed(() => formatDuplicateAudit(duplicateAudit.value) || '没有发现重复节点。');

        const duplicateExamples = computed(() => {
          const examples = duplicateAudit.value?.examples || [];
          return examples.slice(0, 8).map(example => {
            const label = example.category === 'exact'
              ? '完全相同'
              : example.category === 'same-name'
                ? '同名但配置不同'
                : '同一地址，协议不同';
            return {
              example,
              text: `${label}：${example.name}。先出现在「${example.firstSource}」，后又出现在「${example.duplicateSource}」。`
            };
          });
        });

        const findLaterSubscription = (example) => {
          const subs = config.value.subscriptions || [];
          const matches = subs.filter(sub => sub && sub.name === example.duplicateSource);
          if (example.duplicateSource !== example.firstSource) return matches[0] || null;
          return matches[1] || null;
        };

        const keepFirstDuplicateCopy = async () => {
          config.value.deduplicateNodes = true;
          markDirty();
          const ok = await saveConfig(true);
          if (ok) showToast('已保存：完全相同的节点生成时只留先出现的那份。');
        };

        const prefixDuplicateSource = async (example) => {
          const sub = findLaterSubscription(example);
          if (!sub) {
            showToast('找不到后出现的那条订阅', 'error');
            return;
          }
          if (sub.prefix) {
            showToast(`「${sub.name}」已经有前缀 ${sub.prefix}，没有改掉。`);
            return;
          }
          const raw = String(sub.name || '源').replace(/\s+/g, '').slice(0, 8);
          sub.prefix = raw || '源';
          markDirty();
          const ok = await saveConfig(true);
          if (ok) showToast(`已给「${sub.name}」加上前缀「${sub.prefix}」，并保存。它的节点名会和先出现的源分开。`);
        };

        const disableDuplicateSource = async (example) => {
          const sub = findLaterSubscription(example);
          if (!sub) {
            showToast('找不到后出现的那条订阅', 'error');
            return;
          }
          const okDisableDup = await askConfirm({
            title: '停用订阅',
            body: `停用订阅「${sub.name}」？它独有的节点也会一起停用，不只是重复的那几条。`,
            confirmLabel: '停用'
          });
          if (!okDisableDup) return;
          sub.enabled = false;
          await toggleSubEnabled(sub);
        };

        const scanDuplicatesLocal = async () => {
          const subs = (config.value.subscriptions || []).filter(
            sub => sub && sub.enabled !== false && sub.url
          );
          if (!subs.length) {
            showToast('没有已启用的订阅可检查', 'warning');
            return;
          }
          const sources = [];
          const failures = [];
          for (const sub of subs) {
            try {
              const res = await fetch(sub.url, { credentials: 'omit', cache: 'no-store' });
              if (!res.ok) {
                failures.push(sub.name || '未命名');
                continue;
              }
              const content = await res.text();
              if (!content.trim()) {
                failures.push(sub.name || '未命名');
                continue;
              }
              sources.push({
                name: sub.name || '未命名',
                content,
                prefix: sub.prefix || '',
                defaultRegion: sub.defaultRegion || ''
              });
            } catch {
              failures.push(sub.name || '未命名');
            }
          }
          if (!sources.length) {
            showToast('浏览器无法拉取订阅正文（常见原因是跨域 CORS）。订阅链接没有发给服务器。', 'error');
            return;
          }
          const response = await fetch('/api/public/duplicate-audit', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              deduplicateNodes: config.value.deduplicateNodes,
              enableAutoFlags: config.value.enableAutoFlags,
              enableCleanAdAndRate: config.value.enableCleanAdAndRate,
              customRenameRules: config.value.customRenameRules || [],
              sources
            })
          });
          const validation = await response.json();
          if (!response.ok || !validation.valid) {
            showToast(validation.error || '检查失败', 'error');
            return;
          }
          rememberDuplicateAudit(validation.duplicateAudit || {
            exactDuplicateCount: 0,
            sameNameDifferentConfigCount: 0,
            sameEndpointDifferentProtocolCount: 0,
            examples: []
          });
          if (failures.length) {
            showToast(`${duplicateAuditSummary.value}（${failures.length} 个订阅未能从浏览器拉取）`, 'warning');
          } else {
            showToast(duplicateAuditSummary.value);
          }
        };

        const scanDuplicates = async () => {
          duplicateScanBusy.value = true;
          try {
            if (isLocalWorkspace.value) {
              await scanDuplicatesLocal();
              return;
            }
            if (!token.value) {
              showToast('检查重复需要登录云端账号', 'warning');
              return;
            }
            const response = await fetch('/api/config/validate', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify(config.value)
            });
            const validation = await response.json();
            if (!response.ok || !validation.valid) {
              showToast(validation.error || '检查失败', 'error');
              return;
            }
            rememberDuplicateAudit(validation.duplicateAudit || {
              exactDuplicateCount: 0,
              sameNameDifferentConfigCount: 0,
              sameEndpointDifferentProtocolCount: 0,
              examples: []
            });
            showToast(duplicateAuditSummary.value);
          } catch (err) {
            showToast('检查重复失败', 'error');
          } finally {
            duplicateScanBusy.value = false;
          }
        };

        const openSavePreview = async () => {
          const enabledSubscriptions = (config.value.subscriptions || []).filter(s => s && s.enabled !== false).length;
          const previewChanges = computeSavePreviewChanges();
          const fallbackPolicyGroups = plannedVisibleGroups.value.filter(name => !String(name).includes('自动切换'));
          const fallbackRegionGroups = ['有节点的国家 · 自动切换', '🌐 未识别 · 自动切换'];
          if (currentUser.value.isGuest || storageMode.value === 'local') {
            savePreview.value = {
              local: true,
              loading: false,
              loadingGroups: false,
              validationOk: true,
              enabledSubscriptions,
              policyGroups: fallbackPolicyGroups,
              regionGroups: fallbackRegionGroups,
              warnings: [],
              duplicateText: '',
              changes: previewChanges,
              previewError: ''
            };
            showSavePreview.value = true;
            return;
          }

          const fingerprint = subscriptionsPreviewFingerprint();
          const cached = savePreviewValidationCache.value;
          const cacheHit = cached && cached.fingerprint === fingerprint;

          showSavePreview.value = true;
          savePreview.value = {
            local: false,
            loading: false,
            loadingGroups: !cacheHit,
            validationOk: !!cacheHit && cached.validationOk,
            enabledSubscriptions,
            nodes: cacheHit ? cached.data.nodes : null,
            rules: cacheHit ? cached.data.rules : null,
            policyGroups: cacheHit ? cached.data.policyGroups : fallbackPolicyGroups,
            regionGroups: cacheHit ? cached.data.regionGroups : fallbackRegionGroups,
            warnings: cacheHit ? cached.data.warnings : [],
            duplicateText: cacheHit ? cached.data.duplicateText : '',
            changes: previewChanges,
            previewError: ''
          };

          if (cacheHit && cached.data.duplicateAudit) {
            rememberDuplicateAudit(cached.data.duplicateAudit);
          }
          if (cacheHit) {
            return;
          }

          const controller = new AbortController();
          const timeoutId = setTimeout(() => controller.abort(), SAVE_PREVIEW_FETCH_TIMEOUT_MS);
          try {
            const validationResponse = await fetch('/api/config/validate', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify(config.value),
              signal: controller.signal
            });
            const validation = await validationResponse.json();
            if (!validationResponse.ok || !validation.valid) {
              savePreview.value = {
                ...savePreview.value,
                loadingGroups: false,
                validationOk: false,
                previewError: validation.error || '订阅预览未成功，保存时仍会校验配置'
              };
              return;
            }
            const merged = buildSavePreviewFromValidation(validation, computeSavePreviewChanges(), enabledSubscriptions);
            savePreview.value = merged;
            savePreviewValidationCache.value = {
              fingerprint,
              validationOk: true,
              data: {
                nodes: merged.nodes,
                rules: merged.rules,
                policyGroups: merged.policyGroups,
                regionGroups: merged.regionGroups,
                warnings: merged.warnings,
                duplicateText: merged.duplicateText,
                duplicateAudit: validation.duplicateAudit
              }
            };
            rememberDuplicateAudit(validation.duplicateAudit);
          } catch (err) {
            savePreview.value = {
              ...savePreview.value,
              loadingGroups: false,
              validationOk: false,
              previewError: '订阅预览超时或失败，仍可保存（保存时会重新校验）'
            };
          } finally {
            clearTimeout(timeoutId);
          }
        };

        const confirmSavePreview = async () => {
          const validated = !!(savePreview.value && savePreview.value.validationOk);
          showSavePreview.value = false;
          await saveConfig(false, validated);
        };

        // 保存配置 (支持本地 LocalStorage 与云端 AES 加密无缝分支)
        const saveConfig = async (silent = false, alreadyValidated = false) => {
          saving.value = true;
          try {
            if (config.value.mode === 'custom' && editorInstance) {
              config.value.customScript = editorInstance.getValue();
            }

            if (currentUser.value.isGuest || storageMode.value === 'local') {
              const key = getLocalStorageKey();
              localStorage.setItem(key, JSON.stringify(config.value));
              isDirty.value = false;
              commitSavedConfigBaseline();
              if (!silent) {
                showToast('本机配置已保存在这个浏览器。');
              }
              await updateEditorContent();
              return true;
            }

            if (!alreadyValidated) {
              const validationResponse = await fetch('/api/config/validate', {
                method: 'POST',
                headers: {
                  'Content-Type': 'application/json',
                  'Authorization': `Bearer ${token.value}`
                },
                body: JSON.stringify(config.value)
              });
              const validation = await validationResponse.json();
              if (!validationResponse.ok || !validation.valid) {
                showToast(validation.error || '配置校验失败，未保存', 'error');
                return false;
              }
              rememberDuplicateAudit(validation.duplicateAudit);
            }

            const saveHeaders = {
              'Content-Type': 'application/json',
              'Authorization': `Bearer ${token.value}`,
              'X-Config-Revision': String(config.value.revision ?? 0)
            };
            const res = await fetch('/api/config', {
              method: 'POST',
              headers: saveHeaders,
              body: JSON.stringify(config.value)
            });
            const data = await res.json();
            if (res.ok) {
              if (typeof data.revision === 'number') {
                config.value.revision = data.revision;
              }
              isDirty.value = false;
              commitSavedConfigBaseline();
              if (!silent) {
                showToast('配置已发布！订阅直链即刻生效');
              }
              await updateEditorContent();
              return true;
            } else if (res.status === 409) {
              showToast(data.error || '配置已在其他设备更新，请重新加载', 'error');
              if (typeof data.currentRevision === 'number') {
                config.value.revision = data.currentRevision;
              }
              return false;
            } else {
              showToast(data.error || '保存失败', 'error');
              return false;
            }
          } catch (e) {
            showToast('网络错误，保存失败', 'error');
            return false;
          } finally {
            saving.value = false;
          }
        };

        // 纯本地离线单机模式：即时编译并下载客户端配置文件
        const downloadLocalCompiled = async (target) => {
          compilingLocalTarget.value = target;
          try {
            const res = await fetch('/api/public/compile-transient', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({
                config: config.value,
                target,
                clientUa: navigator.userAgent
              })
            });
            const data = await res.json();
            if (res.ok && data.success) {
              const blob = new Blob([data.content], { type: 'text/plain;charset=utf-8' });
              const url = URL.createObjectURL(blob);
              const a = document.createElement('a');
              a.href = url;
              a.download = data.filename || `subhub_${target}_config.txt`;
              document.body.appendChild(a);
              a.click();
              document.body.removeChild(a);
              URL.revokeObjectURL(url);
              showToast(`🎉 成功编译并下载 ${data.filename} (聚合 ${data.nodesCount || 0} 个节点)！`);
            } else {
              showToast(data.error || '编译下载失败', 'error');
            }
          } catch (err) {
            showToast('编译下载失败: ' + err.message, 'error');
          } finally {
            compilingLocalTarget.value = '';
          }
        };

        // 一键彻底抹除云端历史数据 (切换至纯本地离线时使用)
        const purgeCloudData = async () => {
          const accountLabel = currentUser.value?.username || '当前账号';
          const ok = await askConfirm({
            title: '抹掉云端配置',
            body: `账号「${accountLabel}」：这会从服务器上删除这份加密配置。浏览器里的本机副本还在。已经发出的订阅直链也会失效。`,
            confirmLabel: '抹掉云端配置'
          });
          if (!ok) return;
          purgingCloud.value = true;
          try {
            const purgeHeaders = { 'Authorization': `Bearer ${token.value}` };
            if (config.value.revision !== undefined) {
              purgeHeaders['X-Config-Revision'] = String(config.value.revision ?? 0);
            }
            const res = await fetch('/api/config/purge', {
              method: 'DELETE',
              headers: purgeHeaders
            });
            const data = await res.json();
            if (res.ok && data.success) {
              showToast('🗑️ 云端配置数据已彻底物理抹除！');
            } else {
              showToast(data.error || '抹除失败', 'error');
            }
          } catch (e) {
            showToast('抹除失败: ' + e.message, 'error');
          } finally {
            purgingCloud.value = false;
          }
        };

        // 访客一键升级为云端同步账号 (无缝继承本地配置)
        const promoteGuestToCloud = async () => {
          if (!promoteForm.value.username || !promoteForm.value.password) {
            return showToast('请填写新用户名和密码', 'error');
          }
          if (promoteForm.value.password.length < 4) {
            return showToast('密码长度至少 4 位', 'error');
          }
          if (promoteForm.value.password !== promoteForm.value.confirmPassword) {
            return showToast('两次输入的密码不一致', 'error');
          }
          loading.value = true;
          try {
            const res = await fetch('/api/register', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({
                username: promoteForm.value.username.trim(),
                password: promoteForm.value.password,
                initialConfig: config.value
              })
            });
            const data = await res.json();
            if (res.ok && data.success) {
              token.value = data.token;
              currentUser.value = { username: data.username, role: data.role, isGuest: false };
              storageMode.value = 'cloud';
              localStorage.setItem('rule_hub_token', data.token);
              localStorage.setItem('rule_hub_user', JSON.stringify(currentUser.value));
              localStorage.setItem('subhub_storage_mode', 'cloud');
              localStorage.removeItem('subhub_is_guest');
              isGuest.value = false;
              showPromoteModal.value = false;
              showToast('🎉 账号注册成功！当前本地配置已无缝同步至云端！');
              await loadConfig();
            } else {
              showToast(data.error || '升级云端账号失败', 'error');
            }
          } catch (err) {
            showToast('网络错误: ' + err.message, 'error');
          } finally {
            loading.value = false;
          }
        };

        // 重新生成 Token
        const shareHours = ref(24);
        const shareSubUrl = computed(() => {
          if (!config.value.shareToken) return '';
          const origin = publicOrigin.value;
          return `${origin}/api/sub?token=${config.value.shareToken}`;
        });
        const issueShareToken = async (revoke) => {
          if (revoke) {
            const okRevoke = await askConfirm({
              title: '吊销只读分享链接',
              body: '吊销后，这条只读链接会马上不能下载配置。',
              confirmLabel: '吊销'
            });
            if (!okRevoke) return;
          }
          try {
            const res = await fetch('/api/config/share-token', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({ revoke: !!revoke, hours: shareHours.value || 24 })
            });
            const data = await res.json();
            if (!res.ok) {
              showToast(data.error || '分享链接没有生成', 'error');
              return;
            }
            config.value.shareToken = data.token || '';
            config.value.shareTokenExpiresAt = data.expiresAt || null;
            shareQr.value = '';
            if (!revoke && config.value.shareToken) await loadShareQr();
            showToast(revoke ? '只读链接已吊销' : '只读分享链接已生成');
          } catch (err) {
            showToast('分享链接没有生成', 'error');
          }
        };

        const regenerateToken = async () => {
          const okRotate = await askConfirm({
            title: '轮换订阅直链',
            body: '轮换后，你自己的订阅直链会马上失效，客户端要换成新链接。已经发出的只读分享链接不受这次轮换影响。',
            confirmLabel: '轮换'
          });
          if (!okRotate) return;
          try {
            const res = await fetch('/api/regenerate-token', {
              method: 'POST',
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            const data = await res.json();
            if (res.ok) {
              config.value.subscriptionToken = data.token;
              showToast('直链已轮换。旧的主链接已经失效。');
            }
          } catch (e) {
            showToast('Token 生成失败', 'error');
          }
        };

        // 保存订阅有效期
        const saveTokenExpiry = async () => {
          if (!tokenExpiryInput.value) {
            return showToast('请先选择有效日期，或点击设为永久有效', 'error');
          }
          const iso = new Date(`${tokenExpiryInput.value}T23:59:59+08:00`).toISOString();
          try {
            const res = await fetch('/api/set-token-expiry', {
              method: 'POST',
              headers: { 
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}` 
              },
              body: JSON.stringify({ expiresAt: iso })
            });
            const data = await res.json();
            if (res.ok) {
              config.value.tokenExpiresAt = data.tokenExpiresAt;
              showToast('订阅有效期设置成功！');
            }
          } catch (e) {
            showToast('设置有效期失败', 'error');
          }
        };

        // 清除订阅有效期（永久有效）
        const clearTokenExpiry = async () => {
          try {
            const res = await fetch('/api/set-token-expiry', {
              method: 'POST',
              headers: { 
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}` 
              },
              body: JSON.stringify({ expiresAt: null })
            });
            const data = await res.json();
            if (res.ok) {
              config.value.tokenExpiresAt = null;
              tokenExpiryInput.value = '';
              showToast('已设为永久有效！');
            }
          } catch (e) {
            showToast('操作失败', 'error');
          }
        };

        // 修改自身密码
        const showPwdModal = ref(false);
        const openPwdModal = () => {
          pwdForm.value = { oldPassword: '', newPassword: '', confirmPassword: '' };
          showOldPassword.value = false;
          showNewPassword.value = false;
          showConfirmPassword.value = false;
          showPwdModal.value = true;
        };

        const changePassword = async () => {
          if (!pwdForm.value.oldPassword) {
            showToast('请输入当前原密码', 'error');
            return false;
          }
          if (!pwdForm.value.newPassword || pwdForm.value.newPassword.length < 4) {
            showToast('新密码长度至少需要 4 位', 'error');
            return false;
          }
          if (pwdForm.value.newPassword !== pwdForm.value.confirmPassword) {
            showToast('两次输入的新密码不一致，请重新检查！', 'error');
            return false;
          }

          try {
            const res = await fetch('/api/change-password', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({
                oldPassword: pwdForm.value.oldPassword,
                newPassword: pwdForm.value.newPassword
              })
            });
            let data = {};
            try {
              data = await res.json();
            } catch (err) {}
            if (res.ok) {
              showToast('密码修改成功！1.2 秒后强制退出，请使用新密码重新登录');
              pwdForm.value = { oldPassword: '', newPassword: '', confirmPassword: '' };
              showPwdModal.value = false;

              // 强制注销并跳转登录页面
              setTimeout(() => {
                logout();
              }, 1200);
              return true;
            } else {
              showToast(data.error || data.message || '修改密码失败', 'error');
              return false;
            }
          } catch (e) {
            showToast('请求失败: ' + (e.message || '网络异常'), 'error');
            return false;
          }
        };

        const submitChangePassword = async () => {
          await changePassword();
        };

        // 导出个人配置 JSON
        const exportConfigJson = () => {
          const dataStr = "data:text/json;charset=utf-8," + encodeURIComponent(JSON.stringify(config.value, null, 2));
          const dlAnchorElem = document.createElement('a');
          dlAnchorElem.setAttribute("href", dataStr);
          dlAnchorElem.setAttribute("download", `subhub-config-${currentUser.value.username}-${new Date().toISOString().slice(0,10)}.json`);
          dlAnchorElem.click();
          localStorage.setItem('subhub_backup_exported', '1');
          backupExported.value = true;
          showToast('个人配置备份已导出！');
        };
        const loadShareQr = async () => {
          if (!config.value.shareToken || !token.value || isLocalWorkspace.value) {
            shareQr.value = '';
            return;
          }
          try {
            const res = await fetch('/api/config/share-qr', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({ origin: window.location.origin })
            });
            if (!res.ok) {
              shareQr.value = '';
              return;
            }
            const svg = await res.text();
            shareQr.value = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
          } catch {
            shareQr.value = '';
          }
        };
        const sendWebhookTest = async () => {
          if (isLocalWorkspace.value) {
            showToast('站外提醒只在云端模式下发送', 'warning');
            return;
          }
          try {
            const res = await fetch('/api/config/alert-webhook', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({ url: config.value.alertWebhookUrl || '' })
            });
            const data = await res.json().catch(() => ({}));
            showToast(res.ok ? '测试提醒已发出' : (data.error || '测试提醒没有发出'), res.ok ? 'success' : 'error');
          } catch {
            showToast('测试提醒没有发出', 'error');
          }
        };
        const loadPublicVersion = async () => {
          try {
            const res = await fetch('/api/health');
            if (!res.ok) return;
            const data = await res.json();
            if (data.version) {
              versionInfo.value = {
                ...versionInfo.value,
                currentVersion: data.version,
                latestVersion: versionInfo.value.latestVersion || data.version
              };
            }
          } catch {}
        };

        // 导入个人配置 JSON
        const importConfigJson = (event) => {
          const file = event.target.files[0];
          if (!file) return;
          const reader = new FileReader();
          reader.onload = async (e) => {
            try {
              let imported = JSON.parse(e.target.result);
              // Smart detect if user uploaded a full system snapshot file by mistake
              if (imported && imported._type === 'SUBHUB_FULL_SYSTEM_SNAPSHOT') {
                const userCfg = imported.configs?.[currentUser.value.username] || imported.configs?.['admin'];
                if (userCfg) {
                  imported = userCfg;
                  showToast('检测到全站系统快照，已为您自动提取该账号的配置！', 'success');
                } else {
                  return showToast('快照中未找到该账号配置，请前往【用户管理】使用系统快照还原', 'error');
                }
              }
              const oldToken = config.value.subscriptionToken;
              config.value = { ...config.value, ...imported, subscriptionToken: oldToken };
              markDirty();
              showToast('配置已导入，请检查后点击【保存发布】生效！');
            } catch (err) {
              showToast('JSON 解析失败，请确认文件格式正确: ' + err.message, 'error');
            }
          };
          reader.readAsText(file);
          event.target.value = '';
        };

        // ── Admin: 全站系统全量快照备份与还原 ──────────────────────────────────────────
        const systemBackingUp = ref(false);

        const exportSystemSnapshot = async () => {
          systemBackingUp.value = true;
          try {
            const res = await fetch('/api/admin/backup/export', {
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            if (!res.ok) {
              const err = await res.json();
              return showToast(err.error || '导出失败', 'error');
            }
            const blob = await res.blob();
            const url = window.URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = `subhub-system-snapshot-${new Date().toISOString().slice(0, 10)}.json`;
            a.click();
            window.URL.revokeObjectURL(url);
            showToast('🎉 全站系统快照已成功导出！');
          } catch (e) {
            showToast('导出系统快照失败: ' + e.message, 'error');
          } finally {
            systemBackingUp.value = false;
          }
        };

        const handleSystemSnapshotImport = (event) => {
          const file = event.target.files[0];
          if (!file) return;
          const reader = new FileReader();
          reader.onload = async (e) => {
            try {
              const snapshot = JSON.parse(e.target.result);
              if (!snapshot || snapshot._type !== 'SUBHUB_FULL_SYSTEM_SNAPSHOT') {
                return showToast('该文件不是有效的 SubHub 全量系统快照备份', 'error');
              }

              const userCount = snapshot.stats?.userCount || snapshot.users?.length || 0;
              const configCount = snapshot.stats?.configCount || Object.keys(snapshot.configs || {}).length || 0;

              const okImportSnap = await askConfirm({
                title: '还原系统全量快照',
                body: `⚠️ 确认还原系统全量快照？\n\n快照详情：\n- 包含注册用户：${userCount} 个\n- 包含独立配置：${configCount} 份\n- 导出时间：${snapshot.exportedAt || '未知'}\n\n将合并还原数据并立即生效。`,
                confirmLabel: '还原'
              });
              if (!okImportSnap) {
                return;
              }

              const res = await fetch('/api/admin/backup/restore', {
                method: 'POST',
                headers: {
                  'Content-Type': 'application/json',
                  'Authorization': `Bearer ${token.value}`
                },
                body: JSON.stringify({ snapshot, mode: 'merge' })
              });

              const data = await res.json();
              if (res.ok) {
                showToast(data.message || '系统快照还原成功！');
                await loadAdminUsers();
                await loadConfig();
              } else {
                showToast(data.error || '还原失败', 'error');
              }
            } catch (err) {
              showToast('JSON 解析失败，请确认文件格式正确: ' + err.message, 'error');
            }
          };
          reader.readAsText(file);
          event.target.value = '';
        };

        // ── Admin: 定时备份与服务器快照矩阵 ──
        const backupSettings = ref({
          enable_auto_backup: true,
          interval_hours: 24,
          max_retention: 10,
          last_backup_time: null,
        });
        const serverBackups = ref([]);
        const loadingBackups = ref(false);
        const savingBackupSettings = ref(false);
        const creatingBackup = ref(false);
        const selectedBackups = ref([]);
        const batchDeletingBackups = ref(false);

        const toggleSelectAllBackups = () => {
          if (selectedBackups.value.length === serverBackups.value.length && serverBackups.value.length > 0) {
            selectedBackups.value = [];
          } else {
            selectedBackups.value = serverBackups.value.map(b => b.filename);
          }
        };

        const batchDeleteSelectedBackups = async () => {
          if (selectedBackups.value.length === 0) return;
          const okBatchDel = await askConfirm({
            title: '批量删除快照',
            body: `⚠️ 确认批量删除选中的【${selectedBackups.value.length}】份快照文件？删除后不可恢复！`,
            confirmLabel: '删除'
          });
          if (!okBatchDel) return;
          batchDeletingBackups.value = true;
          try {
            const res = await fetch('/api/admin/backups/batch-delete', {
              method: 'POST',
              headers: {
                'Authorization': `Bearer ${token.value}`,
                'Content-Type': 'application/json'
              },
              body: JSON.stringify({ filenames: selectedBackups.value })
            });
            const data = await res.json();
            if (res.ok && data.success) {
              showToast(`🗑️ ${data.message || '批量删除快照成功'}`);
              selectedBackups.value = [];
              await fetchServerBackups();
            } else {
              showToast(data.error || '批量删除失败', 'error');
            }
          } catch (e) {
            showToast('批量删除异常: ' + e.message, 'error');
          } finally {
            batchDeletingBackups.value = false;
          }
        };

        const clearAllServerBackups = async () => {
          if (serverBackups.value.length === 0) return;
          const okClearAll = await askConfirm({
            title: '清空全部服务器快照',
            body: `🚨 危险操作：确认一键【清空全部 ${serverBackups.value.length} 份】服务器快照？\n\n清空后所有备份归档将被物理抹除且无法恢复！`,
            confirmLabel: '清空全部'
          });
          if (!okClearAll) return;
          batchDeletingBackups.value = true;
          try {
            const res = await fetch('/api/admin/backups/clear-all', {
              method: 'POST',
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            const data = await res.json();
            if (res.ok && data.success) {
              showToast(`💥 ${data.message || '已清空全部快照文件'}`);
              selectedBackups.value = [];
              await fetchServerBackups();
            } else {
              showToast(data.error || '清空快照失败', 'error');
            }
          } catch (e) {
            showToast('清空快照异常: ' + e.message, 'error');
          } finally {
            batchDeletingBackups.value = false;
          }
        };

        let isFetchingBackups = false;
        const fetchServerBackups = async () => {
          if (currentUser.value?.role !== 'admin') return;
          if (isFetchingBackups) return;
          isFetchingBackups = true;
          loadingBackups.value = true;
          try {
            const res = await fetch('/api/admin/backups', {
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            if (res.ok) {
              const data = await res.json();
              if (data.settings) backupSettings.value = data.settings;
              if (data.archives) serverBackups.value = data.archives;
            }
          } catch (e) {
            console.error('Failed to fetch server backups:', e);
          } finally {
            loadingBackups.value = false;
            isFetchingBackups = false;
          }
        };

        const saveBackupSettingsHandler = async () => {
          savingBackupSettings.value = true;
          try {
            const res = await fetch('/api/admin/backup/settings', {
              method: 'POST',
              headers: {
                'Authorization': `Bearer ${token.value}`,
                'Content-Type': 'application/json'
              },
              body: JSON.stringify(backupSettings.value)
            });
            const data = await res.json();
            if (res.ok && data.success) {
              showToast('💾 自动定时备份策略已成功更新并生效！');
            } else {
              showToast(data.error || '保存备份设置失败', 'error');
            }
          } catch (e) {
            showToast('保存备份设置异常: ' + e.message, 'error');
          } finally {
            savingBackupSettings.value = false;
          }
        };

        const createServerBackupNow = async () => {
          creatingBackup.value = true;
          try {
            const res = await fetch('/api/admin/backup/create', {
              method: 'POST',
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            const data = await res.json();
            if (res.ok && data.success) {
              showToast('⚡ 服务器端快照生成成功！');
              await fetchServerBackups();
            } else {
              showToast(data.error || '创建备份失败', 'error');
            }
          } catch (e) {
            showToast('创建备份异常: ' + e.message, 'error');
          } finally {
            creatingBackup.value = false;
          }
        };

        const restoreServerBackup = async (filename) => {
          const okRestoreFile = await askConfirm({
            title: '从快照还原全站',
            body: `⚠️ 确认从服务器端快照【${filename}】还原全站数据？\n\n还原后将立即加载该快照中的所有账号与配置！`,
            confirmLabel: '还原'
          });
          if (!okRestoreFile) {
            return;
          }
          try {
            const res = await fetch('/api/admin/backup/restore-file', {
              method: 'POST',
              headers: {
                'Authorization': `Bearer ${token.value}`,
                'Content-Type': 'application/json'
              },
              body: JSON.stringify({ filename })
            });
            const data = await res.json();
            if (res.ok && data.success) {
              showToast('🎉 系统数据已成功从快照完整还原！');
              await fetchConfig();
            } else {
              showToast(data.error || '还原快照失败', 'error');
            }
          } catch (e) {
            showToast('还原快照异常: ' + e.message, 'error');
          }
        };

        const deleteServerBackup = async (filename) => {
          const okDelBackup = await askConfirm({
            title: '删除备份快照',
            body: `确定删除备份文件【${filename}】吗？删除后不可恢复。`,
            confirmLabel: '删除'
          });
          if (!okDelBackup) return;
          try {
            const res = await fetch(`/api/admin/backups/${encodeURIComponent(filename)}`, {
              method: 'DELETE',
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            const data = await res.json();
            if (res.ok && data.success) {
              showToast('备份快照已删除');
              await fetchServerBackups();
            } else {
              showToast(data.error || '删除失败', 'error');
            }
          } catch (e) {
            showToast('删除异常: ' + e.message, 'error');
          }
        };

        const downloadServerBackup = async (filename) => {
          try {
            const res = await fetch(`/api/admin/backups/download/${encodeURIComponent(filename)}`, {
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            if (!res.ok) {
              return showToast('下载快照失败', 'error');
            }
            const blob = await res.blob();
            const url = window.URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = filename;
            a.click();
            window.URL.revokeObjectURL(url);
          } catch (e) {
            showToast('下载快照异常: ' + e.message, 'error');
          }
        };

        const formatFileSize = (bytes) => {
          if (!bytes || bytes === 0) return '0 B';
          const k = 1024;
          const sizes = ['B', 'KB', 'MB', 'GB'];
          const i = Math.floor(Math.log(bytes) / Math.log(k));
          return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
        };

        // 访问与审计日志
        const loadLogs = async () => {
          try {
            const res = await fetch('/api/access-log', {
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            if (res.ok) {
              logs.value = await res.json();
            }
          } catch {}
        };

        const clearLogs = async () => {
          const okClearLogs = await askConfirm({
            title: '清空日志',
            body: '确定要清空所有日志记录吗？',
            confirmLabel: '清空'
          });
          if (!okClearLogs) return;
          try {
            const res = await fetch('/api/access-log/clear', {
              method: 'POST',
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            if (res.ok) {
              logs.value = [];
              showToast('日志已清空！');
            }
          } catch (e) {
            showToast('清空失败: ' + e.message, 'error');
          }
        };

        // Admin: 用户管理
        const loadAdminUsers = async () => {
          if (currentUser.value.role !== 'admin') return;
          loadingUsers.value = true;
          try {
            const res = await fetch('/api/admin/users', {
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            if (res.ok) {
              adminUsers.value = await res.json();
            } else {
              const err = await res.json().catch(() => ({}));
              showToast(err.error || '获取用户列表失败', 'error');
            }
          } catch (e) {
            console.error('Failed to load admin users:', e);
          } finally {
            loadingUsers.value = false;
          }
        };

        const createUser = async () => {
          try {
            const res = await fetch('/api/admin/users', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify(newUser.value)
            });
            const data = await res.json();
            if (res.ok) {
              showToast(`用户 ${newUser.value.username} 创建成功！`);
              newUser.value = { username: '', password: '', role: 'user' };
              await loadAdminUsers();
            } else {
              showToast(data.error || '创建失败', 'error');
            }
          } catch (e) {
            showToast('请求失败', 'error');
          }
        };

        const deleteUser = async (uName) => {
          const okDelUser = await askConfirm({
            title: '删除用户',
            body: `确定删除用户【${uName}】及其所有专属配置吗？此操作无法恢复！`,
            confirmLabel: '删除'
          });
          if (!okDelUser) return;
          try {
            const res = await fetch(`/api/admin/users/${encodeURIComponent(uName)}`, {
              method: 'DELETE',
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            const data = await res.json();
            if (res.ok) {
              showToast(`用户 ${uName} 已删除`);
              await loadAdminUsers();
            } else {
              showToast(data.error || '删除失败', 'error');
            }
          } catch (e) {
            showToast('请求失败', 'error');
          }
        };

        const openAdminResetPwdModal = (uName) => {
          resetTargetUsername.value = uName;
          resetPwdForm.value = { password: '', confirmPassword: '' };
          showResetPassword.value = false;
          showResetConfirmPassword.value = false;
          showAdminResetPwdModal.value = true;
        };

        const generateRandomPasswordForReset = () => {
          const chars = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789!@#$%&*';
          let pwd = '';
          for (let i = 0; i < 12; i++) {
            pwd += chars.charAt(Math.floor(Math.random() * chars.length));
          }
          resetPwdForm.value.password = pwd;
          resetPwdForm.value.confirmPassword = pwd;
          showResetPassword.value = true;
          showResetConfirmPassword.value = true;
          showToast('已随机生成 12 位高强度密码！');
        };

        const submitAdminResetPassword = async () => {
          if (!resetPwdForm.value.password) {
            return showToast('请输入新密码', 'error');
          }
          if (resetPwdForm.value.password.length < 4) {
            return showToast('新密码长度至少 4 位', 'error');
          }
          if (resetPwdForm.value.password !== resetPwdForm.value.confirmPassword) {
            return showToast('两次输入的密码不一致', 'error');
          }
          submittingResetPwd.value = true;
          try {
            const uName = resetTargetUsername.value;
            const res = await fetch(`/api/admin/users/${encodeURIComponent(uName)}/reset-password`, {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({ newPassword: resetPwdForm.value.password })
            });
            const data = await res.json();
            if (res.ok) {
              showToast(`用户【${uName}】的密码已成功重置！`);
              showAdminResetPwdModal.value = false;
            } else {
              showToast(data.error || '重置密码失败', 'error');
            }
          } catch (e) {
            showToast('请求失败: ' + e.message, 'error');
          } finally {
            submittingResetPwd.value = false;
          }
        };

        const resetUserConfig = async (uName) => {
          const okResetCfg = await askConfirm({
            title: '重置用户配置',
            body: `确定要清空重置用户【${uName}】的全部订阅与节点数据吗？此操作不可逆！`,
            confirmLabel: '重置'
          });
          if (!okResetCfg) return;
          try {
            const res = await fetch(`/api/admin/users/${encodeURIComponent(uName)}/reset-config`, {
              method: 'POST',
              headers: {
                'Authorization': `Bearer ${token.value}`
              }
            });
            const data = await res.json();
            if (res.ok && data.success) {
              showToast(data.message || `用户【${uName}】的数据已成功重置！`);
            } else {
              showToast(data.error || '重置失败', 'error');
            }
          } catch (e) {
            showToast('网络请求失败', 'error');
          }
        };

        const updateUserRole = async (u) => {
          try {
            const res = await fetch(`/api/admin/users/${encodeURIComponent(u.username)}/role`, {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({ role: u.role })
            });
            const data = await res.json();
            if (res.ok) {
              showToast(data.message || `已成功更新【${u.username}】权限！`);
            } else {
              showToast(data.error || '修改权限失败', 'error');
              await loadAdminUsers();
            }
          } catch (e) {
            showToast('网络错误，修改权限失败', 'error');
            await loadAdminUsers();
          }
        };

        const openBanModal = (u) => {
          banTargetUser.value = u;
          banDurationType.value = '1h';
          banCustomUntil.value = '';
          banReason.value = '';
          showBanModal.value = true;
        };

        const confirmBanUser = async () => {
          if (!banTargetUser.value) return;
          let durationMinutes = null;
          let disabledUntil = null;

          if (banDurationType.value === 'permanent') {
            durationMinutes = null;
            disabledUntil = null;
          } else if (banDurationType.value === 'custom') {
            if (!banCustomUntil.value) {
              return showToast('请指定自定义解禁日期与时间', 'error');
            }
            const d = new Date(banCustomUntil.value);
            if (isNaN(d.getTime()) || d.getTime() <= Date.now()) {
              return showToast('自定义解禁时间必须晚于当前时间', 'error');
            }
            disabledUntil = d.toISOString();
          } else {
            const minutesMap = {
              '10m': 10,
              '1h': 60,
              '24h': 1440,
              '7d': 10080,
              '30d': 43200
            };
            durationMinutes = minutesMap[banDurationType.value] || 60;
          }

          try {
            const res = await fetch(`/api/admin/users/${encodeURIComponent(banTargetUser.value.username)}/status`, {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({
                disabled: true,
                durationMinutes,
                disabledUntil,
                reason: banReason.value.trim()
              })
            });
            const data = await res.json();
            if (res.ok) {
              showToast(data.message || `已成功禁用用户【${banTargetUser.value.username}】！`);
              showBanModal.value = false;
              await loadAdminUsers();
            } else {
              showToast(data.error || '操作失败', 'error');
            }
          } catch (e) {
            showToast('网络错误，操作失败', 'error');
          }
        };

        const unbanUser = async (u) => {
          const okUnban = await askConfirm({
            title: '解禁用户',
            body: `确定要立即解禁并恢复用户【${u.username}】吗？\n\n解禁后：\n1. 该用户可正常登录 Web 管理端\n2. 客户端订阅将立即恢复正常下发`,
            confirmLabel: '解禁'
          });
          if (!okUnban) {
            return;
          }
          try {
            const res = await fetch(`/api/admin/users/${encodeURIComponent(u.username)}/status`, {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({ disabled: false })
            });
            const data = await res.json();
            if (res.ok) {
              showToast(data.message || `已成功解禁用户【${u.username}】！`);
              await loadAdminUsers();
            } else {
              showToast(data.error || '解禁失败', 'error');
            }
          } catch (e) {
            showToast('网络错误，解禁失败', 'error');
          }
        };

        // 系统全局设置与自定义域名绑定方法
        const saveAllowRegistration = async (allow) => {
          try {
            const res = await fetch('/api/admin/system/settings', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({ allowRegistration: !!allow })
            });
            const data = await res.json();
            if (res.ok && data.settings) {
              systemSettings.value = data.settings;
              showToast(allow ? '已允许公开注册' : '已关闭公开注册');
            } else {
              showToast(data.error || '保存注册开关失败', 'error');
            }
          } catch (e) {
            showToast('网络错误，保存注册开关失败', 'error');
          }
        };

        const loadSystemSettings = async () => {
          try {
            const url = currentUser.value?.role === 'admin' ? '/api/admin/system/settings' : '/api/system/public-settings';
            const headers = token.value ? { 'Authorization': `Bearer ${token.value}` } : {};
            const res = await fetch(url, { headers });
            if (res.ok) {
              const data = await res.json();
              systemSettings.value = data;
              if (data.allowRegistration === false) {
                authMode.value = 'login';
              }
              if (data.customDomain) {
                applySavedDomainToForm(data.customDomain);
              }
            }
          } catch {}
        };

        const testDnsResolution = async () => {
          const probeHost = domainHostForReverseProxy(domainHost.value);
          if (!probeHost) {
            return showToast('请先输入要测试的域名', 'error');
          }
          testingDns.value = true;
          dnsTestResult.value = null;
          try {
            const res = await fetch('/api/admin/system/domain/test', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({ domain: probeHost })
            });
            const data = await res.json();
            dnsTestResult.value = {
              ...data,
              ok: data.success === true,
              resolvedIps: data.ips || data.resolvedIps
            };
            if (data.success) {
              showToast(data.message || 'DNS 解析探测完成！');
            } else {
              showToast(data.error || 'DNS 解析失败', 'error');
            }
          } catch (e) {
            showToast('网络错误，DNS 探测失败', 'error');
          } finally {
            testingDns.value = false;
          }
        };

        const saveSystemDomainSettings = async () => {
          const targetDomain = buildCustomDomainFromFields(
            domainScheme.value,
            domainHost.value,
            domainPort.value
          );
          savingDomain.value = true;
          try {
            const res = await fetch('/api/admin/system/settings', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({
                customDomain: targetDomain,
                enableHttpsRedirect: systemSettings.value.enableHttpsRedirect
              })
            });
            const data = await res.json();
            if (res.ok) {
              systemSettings.value = data.settings;
              if (data.settings?.customDomain) {
                applySavedDomainToForm(data.settings.customDomain);
              }
              const saved = data.settings?.customDomain;
              if (saved) {
                showToast(`公开访问地址已保存为 ${saved}，全站订阅直链已同步更新。`);
              } else {
                showToast('已解除自定义域名，直链回退为当前访问地址。');
              }
            } else {
              showToast(data.error || '保存域名失败', 'error');
            }
          } catch (e) {
            showToast('网络错误，保存域名失败', 'error');
          } finally {
            savingDomain.value = false;
          }
        };

        const clearSystemDomain = async () => {
          const okClearDomain = await askConfirm({
            title: '解除域名绑定',
            body: '确定要解除域名绑定并回退至默认 IP 直连吗？',
            confirmLabel: '解除绑定'
          });
          if (!okClearDomain) return;
          domainScheme.value = 'https';
          domainHost.value = '';
          domainPort.value = '';
          dnsTestResult.value = null;
          await saveSystemDomainSettings();
        };

                const targetAccessUrl = computed(() => {
          if (systemSettings.value.customDomain) {
            return systemSettings.value.customDomain;
          }
          const host = cleanHostnameInput.value;
          const port = sslPort.value || subhubListenPort.value;
          if (sslModalTab.value === 'direct' || sslEngine.value === 'direct') {
            return (port === '80' || port === '443') ? `http://${host}` : `http://${host}:${port}`;
          }
          if (port === '443') return `https://${host}`;
          if (port === '80') return `http://${host}`;
          return `https://${host}:${port}`;
        });

        const targetPreviewUrl = computed(() => {
          const host = cleanHostnameInput.value;
          const port = sslPort.value || subhubListenPort.value;
          const proto = window.location.protocol;
          if (sslEngine.value === 'direct') {
            return (port === '80' || port === '443') ? `${proto}//${host}/api/sub?token=...` : `${proto}//${host}:${port}/api/sub?token=...`;
          }
          if (port === '443') {
            return `https://${host}/api/sub?token=...`;
          }
          if (port === '80') {
            return `http://${host}/api/sub?token=...`;
          }
          return `https://${host}:${port}/api/sub?token=...`;
        });

        const quickBindCurrentPort = async () => {
          if (!canQuickBindListenPort.value) {
            return showToast(
              '您正通过反向代理的标准 HTTPS 域名访问面板（地址栏无监听端口）。请使用 https://域名 保存公开地址；若需绑定应用端口，请在浏览器中直接打开 Sub Hub 监听端口。',
              'error'
            );
          }
          const host = domainHostForReverseProxy(domainHost.value);
          if (!host) {
            return showToast('请先在输入框填入您的域名', 'error');
          }
          const listen = subhubListenPort.value;
          const okPortBind = await askConfirm({
            title: '绑定非标准端口直链',
            body: `将把公开地址设为 http://${host}:${listen}（Sub Hub 监听端口）。对外访问通常应使用反向代理提供的 HTTPS 标准域名（无端口）。确定继续？`,
            confirmLabel: '绑定监听端口'
          });
          if (!okPortBind) return;
          domainScheme.value = 'http';
          domainHost.value = host;
          domainPort.value = listen;
          await saveSystemDomainSettings();
        };

        
        const submitCustomCert = async () => {
          if (!customCertPem.value.trim() || !customKeyPem.value.trim()) {
            return showToast('请填写完整的证书公钥与私钥', 'error');
          }
          savingCustomCert.value = true;
          try {
            const res = await fetch('/api/admin/system/ssl/custom-cert', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({
                cert: customCertPem.value.trim(),
                key: customKeyPem.value.trim(),
                domain: cleanHostnameInput.value
              })
            });
            const data = await res.json();
            if (res.ok) {
              systemSettings.value = data.settings;
              showToast(data.message || '🎉 自定义 SSL 证书已成功保存并生效！');
              showSslModal.value = false;
            } else {
              showToast(data.error || '保存证书失败', 'error');
            }
          } catch (e) {
            showToast('网络错误，保存证书失败', 'error');
          } finally {
            savingCustomCert.value = false;
          }
        };

        const generateSelfSignedCert = async () => {
          generatingSelfSigned.value = true;
          try {
            const res = await fetch('/api/admin/system/ssl/generate-self-signed', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({
                domain: cleanHostnameInput.value
              })
            });
            const data = await res.json();
            if (res.ok) {
              systemSettings.value = data.settings;
              showToast(data.message || '🎉 成功生成 10 年期原生 TLS 证书！');
              showSslModal.value = false;
            } else {
              showToast(data.error || '生成自签证书失败', 'error');
            }
          } catch (e) {
            showToast('网络错误，生成自签证书失败', 'error');
          } finally {
            generatingSelfSigned.value = false;
          }
        };

        const openSslModal = () => {
          if (!domainHostForReverseProxy(domainHost.value)) {
            return showToast('请先输入公开域名', 'error');
          }
          scrollToDomainGuide('caddy');
          showToast('Sub Hub 不会在容器内自动安装 Caddy/Nginx 或签发证书。请按下方指引在宿主机配置反代与 TLS，再保存域名绑定。', 'success');
        };

        const executeSslProvision = async () => {
          const raw = domainHostForReverseProxy(domainHost.value);
          if (!raw) {
            return showToast('请输入有效的域名', 'error');
          }
          provisioningSsl.value = true;
          sslProvisionSuccess.value = false;
          sslProvisionLogs.value =
            'ℹ️ Sub Hub 服务端不提供在宿主机安装反向代理、申请 Let\'s Encrypt 或改写防火墙的一键能力。\n' +
            '请复制下方 Caddy/Nginx 示例，在服务器上自行配置 TLS 与反代，然后在设置页保存 https://您的域名。\n\n';

          try {
            const res = await fetch('/api/admin/system/ssl/provision', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({
                domain: raw,
                port: sslPort.value,
                engine: sslEngine.value
              })
            });
            const data = await res.json();
            if (res.ok && data.success) {
              if (data.logs) {
                sslProvisionLogs.value += data.logs + '\n\n';
              }
              if (data.isDocker) {
                sslProvisionLogs.value += `ℹ️ ${data.message}\n${data.command}\n`;
                showToast(data.message);
                provisioningSsl.value = false;
                return;
              }
              sslProvisionLogs.value += `🎉 ${data.message}\n`;
              sslProvisionSuccess.value = true;
              if (data.settings) {
                systemSettings.value = data.settings;
              }
              showToast('🎉 配置已成功应用！全站订阅直链已就绪！');
            } else {
              const err = data.error || '服务端未提供自动签发/反代配置';
              sslProvisionLogs.value += `❌ ${err}\n`;
              showToast(err, 'error');
              scrollToDomainGuide(sslEngine.value === 'nginx' ? 'nginx' : 'caddy');
            }
          } catch (e) {
            sslProvisionLogs.value += `❌ 请求异常: ${e.message}\n`;
            showToast('网络请求异常', 'error');
          } finally {
            provisioningSsl.value = false;
          }
        };

        const cleanHostnameInput = computed(() => {
          const hostOnly = domainHostForReverseProxy(domainHost.value);
          return hostOnly || 'sub.yourdomain.com';
        });

        /** Sub Hub 进程实际监听端口（来自系统设置，非浏览器地址栏对外端口） */
        const subhubListenPort = computed(() => {
          const configured = Number(systemSettings.value?.serverPort);
          if (Number.isFinite(configured) && configured > 0 && configured <= 65535) {
            return String(configured);
          }
          if (window.location.port) return window.location.port;
          return '3000';
        });

        /** 仅当浏览器 URL 显式带有与监听端口一致的端口时，才允许「绑定监听端口」 */
        const canQuickBindListenPort = computed(() => {
          const browserPort = window.location.port;
          return !!browserPort && browserPort === subhubListenPort.value;
        });

        const caddyConfigPreview = computed(() => {
          const host = domainHostForReverseProxy(domainHost.value) || cleanHostnameInput.value;
          const port = subhubListenPort.value;
          return `${host} {\n    reverse_proxy 127.0.0.1:${port}\n}`;
        });

        const nginxConfigPreview = computed(() => {
          const host = domainHostForReverseProxy(domainHost.value) || cleanHostnameInput.value;
          const port = subhubListenPort.value;
          return `server {\n    server_name ${host};\n    location / {\n        proxy_pass http://127.0.0.1:${port};\n        proxy_set_header Host $host;\n        proxy_set_header X-Real-IP $remote_addr;\n        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;\n        proxy_set_header X-Forwarded-Proto $scheme;\n    }\n}`;
        });

        const copyCaddyConfig = () => {
          copyCode(caddyConfigPreview.value);
        };

        const copyNginxConfig = () => {
          copyCode(nginxConfigPreview.value);
        };

        // 切换模式
        const switchMode = (mode) => {
          config.value.mode = mode;
          markDirty();
          updateEditorContent();
        };

        // 更新代码编辑器内容
        const updateEditorContent = async () => {
          await nextTick();
          const container = document.getElementById('code-editor-container');
          if (!container) return;

          let code = '';
          if (config.value.mode === 'custom') {
            code = config.value.customScript || '';
          } else {
            try {
              const res = await fetch('/api/preview', {
                method: 'POST',
                headers: {
                  'Content-Type': 'application/json',
                  'Authorization': `Bearer ${token.value}`
                },
                body: JSON.stringify(config.value)
              });
              const d = await res.json();
              code = d.js || '';
            } catch {}
          }

          if (!editorInstance) {
            editorInstance = CodeMirror(container, {
              value: code,
              mode: 'javascript',
              theme: 'dracula',
              lineNumbers: true,
              tabSize: 2,
              readOnly: config.value.mode === 'gui'
            });
            editorInstance.on('change', () => {
              if (config.value.mode === 'custom') {
                markDirty();
              }
            });
          } else {
            editorInstance.setValue(code);
            editorInstance.setOption('readOnly', config.value.mode === 'gui');
          }

          setTimeout(() => {
            if (editorInstance) {
              editorInstance.refresh();
            }
          }, 60);
        };

        // 逆向导入 JS 模态框与方法
        const showJsImportModal = ref(false);
        const jsImportInput = ref('');

        const openJsImportModal = () => {
          jsImportInput.value = '';
          showJsImportModal.value = true;
        };

        const handleJsImport = () => {
          const raw = jsImportInput.value;
          if (!raw || !raw.trim()) {
            return showToast('请先粘贴 JS 预处理脚本代码', 'error');
          }
          const parsed = parseJsToConfig(raw);
          if (!parsed) {
            return showToast('JS 解析失败，未识别到有效规则', 'error');
          }
          const oldToken = config.value.subscriptionToken;
          const oldExpiry = config.value.tokenExpiresAt;
          config.value = {
            ...config.value,
            ...parsed,
            subscriptionToken: oldToken,
            tokenExpiresAt: oldExpiry
          };
          markDirty();
          showJsImportModal.value = false;
          activeTab.value = 'gui';
          const totalRules = (parsed.proxyDomains.length + parsed.proxyKeywords.length + parsed.proxyIps.length + parsed.proxyProcesses.length +
                              parsed.directDomains.length + parsed.directKeywords.length + parsed.directIps.length + parsed.directProcesses.length);
          showToast(`已成功从 JS 逆向提取 ${totalRules} 条规则并导入 GUI！`);
        };

        const parseCurrentEditorToGui = () => {
          if (!editorInstance) return;
          const code = editorInstance.getValue();
          if (!code || !code.trim()) {
            return showToast('编辑器代码为空', 'error');
          }
          const parsed = parseJsToConfig(code);
          if (!parsed) {
            return showToast('解析失败，未提取到有效规则', 'error');
          }
          const oldToken = config.value.subscriptionToken;
          const oldExpiry = config.value.tokenExpiresAt;
          config.value = {
            ...config.value,
            ...parsed,
            mode: 'gui',
            subscriptionToken: oldToken,
            tokenExpiresAt: oldExpiry
          };
          markDirty();
          activeTab.value = 'gui';
          const totalRules = (parsed.proxyDomains.length + parsed.proxyKeywords.length + parsed.proxyIps.length + parsed.proxyProcesses.length +
                              parsed.directDomains.length + parsed.directKeywords.length + parsed.directIps.length + parsed.directProcesses.length);
          showToast(`成功解析并映射到 GUI（包含 ${totalRules} 条规则与加速配置）！`);
        };

        const fetchVersionInfo = async (silent = false, doCheck = false, options = {}) => {
          const { autoPrompt = false } = options;
          if (!token.value) return;
          if (doCheck) checkingVersion.value = true;
          try {
            const url = doCheck ? '/api/system/version?check=true' : '/api/system/version';
            const res = await fetch(url, {
              headers: { 'Authorization': `Bearer ${token.value}` }
            });
            if (res.ok) {
              const data = await res.json();
              versionInfo.value = {
                ...data,
                lastCheckTime: new Date().toLocaleTimeString()
              };
              if (doCheck && !silent) {
                if (data.checkError) {
                  showToast(data.checkError, 'error');
                } else if (data.hasUpdate) {
                  showToast(`🚀 发现官方新版本 v${data.latestVersion}！`);
                } else {
                  showToast(`🟢 当前已是最新版本 (v${data.currentVersion})`);
                }
              }
              if (autoPrompt && doCheck) {
                maybeShowAutoUpdatePrompt();
              }
            }
          } catch (e) {
            if (doCheck && !silent) showToast('检查更新失败，请稍后重试', 'error');
          } finally {
            checkingVersion.value = false;
          }
        };

        const openSystemUpdateConfirm = (targetVerObj = null) => {
          if (targetVerObj) {
            targetUpdateVersion.value = targetVerObj.version;
            targetUpdateName.value = targetVerObj.name || `v${targetVerObj.version}`;
            targetUpdateType.value = targetVerObj.actionType || (compareVersions(targetVerObj.version, versionInfo.value.currentVersion) > 0 ? 'upgrade' : 'rollback');
          } else {
            targetUpdateVersion.value = versionInfo.value.latestVersion || versionInfo.value.currentVersion;
            targetUpdateName.value = `v${targetUpdateVersion.value}`;
            targetUpdateType.value = 'upgrade';
          }
          updateLogs.value = `准备就绪，点击下方按钮开始切换至 v${targetUpdateVersion.value}...`;
          showUpdateModal.value = true;
        };

        const executeSystemUpdate = async () => {
          updatingSystem.value = true;
          const targetTag = targetUpdateVersion.value ? `v${targetUpdateVersion.value.replace(/^v/, '')}` : '最新稳定版';
          updateLogs.value = `🚀 正在向服务端发起【版本切换 -> ${targetTag}】流水线...\n\n`;
          try {
            const res = await fetch('/api/system/update', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token.value}`
              },
              body: JSON.stringify({
                targetVersion: targetUpdateVersion.value || 'latest'
              })
            });
            const data = await res.json();
            if (res.ok) {
              if (data.logs) {
                updateLogs.value += data.logs + '\n\n';
              }
              if (data.isDockerManual) {
                updateLogs.value += `ℹ️ ${data.message}\n${data.command}\n`;
                showToast(data.message);
                updatingSystem.value = false;
                return;
              }
              updateLogs.value += '🎉 ' + data.message + '\n';
              showToast(data.message);
              
              // Countdown to reload
              let seconds = 3;
              const timer = setInterval(() => {
                seconds--;
                if (seconds <= 0) {
                  clearInterval(timer);
                  window.location.reload();
                } else {
                  updateLogs.value += `⏳ ${seconds} 秒后自动刷新页面...\n`;
                }
              }, 1000);
            } else {
              updateLogs.value += `❌ 版本切换失败: ${data.error || '未知错误'}\n`;
              showToast(data.error || '版本切换失败', 'error');
              updatingSystem.value = false;
            }
          } catch (e) {
            updateLogs.value += `❌ 请求异常: ${e.message}\n`;
            showToast('版本切换请求异常', 'error');
            updatingSystem.value = false;
          }
        };

        watch(settingsMenuItems, () => {
          ensureValidSettingsSection();
        });

        watch(guiMenuItems, () => {
          ensureValidGuiSection();
        });

        watch(activeTab, (newTab) => {
          if (newTab === 'editor') {
            updateEditorContent();
          } else if (newTab === 'gui') {
            ensureValidGuiSection();
          } else if (newTab === 'logs') {
            loadLogs();
          } else if (newTab === 'users' || newTab === 'settings') {
            if (newTab === 'users') {
              settingsSection.value = 'users';
            }
            ensureValidSettingsSection();
            if (currentUser.value?.role === 'admin') {
              loadAdminUsers();
              loadSystemSettings();
              fetchServerBackups();
            }
          }
        });

        // 离开页面前防丢提示
        window.addEventListener('beforeunload', (e) => {
          if (isDirty.value) {
            e.preventDefault();
            e.returnValue = '';
          }
        });

        onMounted(async () => {
          ensureValidGuiSection();
          loadPublicVersion();
          loadSystemSettings();
          // 1. 若本地为免登录访客模式，优先加载本地离线配置
          if (savedIsGuest) {
            await loadConfig();
            return;
          }

          // 2. 若本地已存有 Token 与用户信息，优先保持已登录状态渲染页面，避免刷新闪烁
          if (token.value) {
            const savedUserStr = localStorage.getItem('rule_hub_user');
            if (savedUserStr) {
              try { currentUser.value = JSON.parse(savedUserStr); } catch {}
            }
            await loadConfig();
            loadSystemSettings();
            if (currentUser.value?.role === 'admin') {
              loadAdminUsers();
              fetchServerBackups();
            }
            fetchVersionInfo(true, false); // 仅加载本地版本元信息，不自动发起远端检查
            loadShareQr();
          }

          // 2. 后台静默校验 Session 有效性
          try {
            const res = await fetch('/api/me', {
              headers: token.value ? { 'Authorization': `Bearer ${token.value}` } : {}
            });
            if (res.ok) {
              const data = await res.json();
              if (data.success) {
                currentUser.value = { username: data.username, role: data.role, isGuest: false };
                isLoggedIn.value = true;
                localStorage.setItem('rule_hub_user', JSON.stringify(currentUser.value));
                if (data.role === 'admin') {
                  loadAdminUsers();
                  loadSystemSettings();
                  fetchServerBackups();
                  await triggerAdminAutoUpdateCheck();
                }
              }
            } else if (res.status === 401 || res.status === 403) {
              logout();
            }
          } catch {}
        });

        return {
          authMode,
          registerPasswordConfirm,
          isLoggedIn,
          usernameInput,
          passwordInput,
          loading,
          saving,
          activeTab,
          settingsSection,
          settingsMenuItems,
          visibleSettingsSection,
          selectSettingsSection,
          guiSection,
          guiMenuItems,
          visibleGuiSection,
          selectGuiSection,
          proxyTab,
          directTab,
          config,
          currentUser,
          showDnsConfig,
          showCoreConfig,
          showExtraSubFormats,
          showJsImportModal,
          jsImportInput,
          showSubModal,
          showPwdModal,
          openPwdModal,
          submitChangePassword,
          subForm,
          subtTesting,
          subTestResult,
          refreshingSubs,
          totalTrafficStats,
          isDirty,
          markDirty,
          pwdForm,
          showLoginPassword,
          showRegisterPassword,
          showRegisterConfirmPassword,
          showOldPassword,
          showNewPassword,
          showConfirmPassword,
          tokenExpiryInput,
          logs,
          adminUsers,
          loadingUsers,
          newUser,
          toast,
          subscriptionUrl,
          clashYamlUrl,
          smartSubUrl,
          base64Url,
          shadowrocketConfigUrl,
          singBoxUrl,
          surgeUrl,
          surgeConfUrl,
          surgeListUrl,
          uaSniffPreview,
          forcedTargetLinks,
          isTokenExpired,
          formatBytes,
          formatDate,
          formatFullTime,
          calcDaysLeft,
          getSubExpireInfo,
          storageMode,
          isGuest,
          enterGuestOfflineMode,
          downloadLocalCompiled,
          compilingLocalTarget,
          purgeCloudData,
          purgingCloud,
          showPromoteModal,
          showBoundaryModal,
          showStartChooser,
          chooseStart,
          resetStartChoice,
          showBackupMenu,
          plannedVisibleGroups,
          autoTestFoldHint,
          renameFoldHint,
          speedFoldHint,
          probeEstimateText,
          showSavePreview,
          savePreview,
          savePreviewBusy,
          openSavePreview,
          confirmSavePreview,
          trafficAlerts,
          quotaAlertPercent,
          expireAlertDays,
          setQuotaAlert,
          setExpireAlert,
          dismissAlert,
          subHealthLine,
          duplicateAudit,
          duplicateScanNeedsCloud,
          duplicateScanBusy,
          duplicateAuditSummary,
          duplicateExamples,
          scanDuplicates,
          keepFirstDuplicateCopy,
          prefixDuplicateSource,
          disableDuplicateSource,
          promoteForm,
          promoteGuestToCloud,
          login,
          register,
          logout,
          discardUnsavedChanges,
          saveConfig,
          restoreConfigHistory,
          regenerateToken,
          shareHours,
          shareSubUrl,
          shareQr,
          issueShareToken,
          isLocalWorkspace,
          localRecordSummary,
          showBackupReminder,
          backupReminderDismissed,
          confirmDialog,
          settleConfirm,
          configHistoryPickerDialog,
          settleConfigHistoryPick,
          formatConfigHistorySavedAt,
          selectedSubIds,
          revealedSubUrls,
          toggleSubSelection,
          moveSubscription,
          canMoveSubscription,
          dragSubId,
          dragOverSubId,
          onSubDragStart,
          onSubDragEnd,
          onSubDragOver,
          onSubDragLeave,
          onSubDrop,
          bulkSubscriptions,
          sendWebhookTest,
          saveTokenExpiry,
          clearTokenExpiry,
          changePassword,
          exportConfigJson,
          importConfigJson,
          openJsImportModal,
          handleJsImport,
          parseCurrentEditorToGui,
          openAddSubModal,
          openEditSubModal,
          sortedSubscriptions,
          subscriptionStatusFilter,
          displaySubscriptions,
          canReorderSubscriptions,
          setExpirePreset,
          testSubLink,
          testSingleSub,
          availableAutoTestRegions,
          scenarioPoolScenes,
          ensureScenarioPool,
          toggleScenarioPool,
          isScenarioPoolRegionSelected,
          toggleScenarioPoolRegion,
          setScenarioPoolRegions,
          updateScenarioPoolField,
          rulePreviewQuery,
          rulePreviewHit,
          ruleConflictHints,
          rulePreviewLoading,
          ruleGeositeLoaded,
          ruleGeositeSourceLabel,
          refreshRulePreview,
          refreshBuiltinRules,
          toggleBuiltinRulesPanel,
          showBuiltinRulesPanel,
          builtinRulesView,
          builtinRulesLoading,
          refreshGeositeCache,
          removeConflictHintEntry,
          cleanupAllRemovableConflicts,
          removableConflictHints,
          ruleAssistantOpen,
          ruleAssistantInput,
          ruleAssistantLoading,
          ruleAssistantMessages,
          ruleAssistantExamples,
          openRuleAssistant,
          closeRuleAssistant,
          clearRuleAssistantChat,
          submitRuleAssistantInput,
          ruleAssistantPickAmbiguous,
          applyRuleAssistantAction,
          undoRuleAssistantLast,
          isRegionSelectedForAutoTest,
          toggleRegionInAutoTest,
          selectCommonRegions,
          selectAllRegions,
          isNodeInAutoTest,
          toggleNodeAutoTest,
          bulkSetAutoTest,
          countAutoTestInSub,
          resetAllExcludedNodes,
          activeInspectSubId,
          inspectLoading,
          inspectNodesList,
          toggleInspectNodes,
          saveSubForm,
          deleteSub,
          toggleSubEnabled,
          refreshAllSubs,
          loadLogs,
          clearLogs,
          loadAdminUsers,
          createUser,
          deleteUser,
          updateUserRole,
          showBanModal,
          banTargetUser,
          banDurationType,
          banCustomUntil,
          banReason,
          calculatedBanUntilPreview,
          openBanModal,
          confirmBanUser,
          unbanUser,
          formatBanCountdown,
          showAdminResetPwdModal,
          resetTargetUsername,
          resetPwdForm,
          showResetPassword,
          showResetConfirmPassword,
          submittingResetPwd,
          openAdminResetPwdModal,
          generateRandomPasswordForReset,
          submitAdminResetPassword,
          resetUserConfig,
          copySmartSubUrl,
          copyRulesJsUrl,
          rulesJsUrl,
          copyUrl,
          copyClashUrl,
          copyBase64Url,
          copyShadowrocketConfigUrl,
          copySingBoxUrl,
          copySurgeUrl,
          copySurgeConfUrl,
          copySurgeListUrl,
          copyForcedTargetUrl,
          copyCode,
          switchMode,
          switchAuthMode,
          testSampleNodeName,
          testSampleServerHost,
          addRenameRule,
          removeRenameRule,
          previewRenamedResult,
          healthTesting,
          healthResults,
          runNodeHealthCheck,
          subscriptionRefreshStatuses,
          systemBackingUp,
          exportSystemSnapshot,
          handleSystemSnapshotImport,
          versionInfo,
          checkingVersion,
          updatingSystem,
          updateLogs,
          clientCategory,
          clientRulesSubTab,
          clientSubsSubTab,
          showVersionModal,
          openVersionModal,
          showUpdateModal,
          showAutoUpdateDialog,
          dismissUpdatePromptThisVisit,
          dismissUpdateReminderForVersion,
          startAutoUpdateFromPrompt,
          pendingUpgradeVersions,
          autoUpdateHasReleaseNotes,
          versionHasDisplayableNotes,
          fetchVersionInfo,
          openSystemUpdateConfirm,
          executeSystemUpdate,
          expandedVersions,
          targetUpdateVersion,
          targetUpdateType,
          targetUpdateName,
          toggleVersionDetails,
          getVersionHighlights,
          renderChangelogHtml,
          systemSettings,
          domainScheme,
          domainHost,
          domainPort,
          testingDns,
          dnsTestResult,
          savingDomain,
          domainGuideTab,
          hostWithoutPort,
          publicOrigin,
          publicOriginPreview,
          defaultDirectSubPreview,
          boundLinkPreviewLabel,
          savedDomainUsesNonStandardPort,
          pendingCustomDomain,
          testDnsResolution,
          saveSystemDomainSettings,
          clearSystemDomain,
          loadSystemSettings,
          saveAllowRegistration,
          applyStandardHttpsBinding,
          scrollToDomainGuide,
          subhubListenPort,
          canQuickBindListenPort,
          showSslModal,
          sslEngine,
          sslPort,
          sslModalTab,
          customCertPem,
          customKeyPem,
          savingCustomCert,
          generatingSelfSigned,
          submitCustomCert,
          generateSelfSignedCert,
          targetAccessUrl,
          targetPreviewUrl,
          quickBindCurrentPort,
          provisioningSsl,
          sslProvisionLogs,
          sslProvisionSuccess,
          openSslModal,
          executeSslProvision,
          cleanHostnameInput,
          caddyConfigPreview,
          nginxConfigPreview,
          copyCaddyConfig,
          copyNginxConfig,
          backupSettings,
          serverBackups,
          loadingBackups,
          savingBackupSettings,
          creatingBackup,
          selectedBackups,
          batchDeletingBackups,
          toggleSelectAllBackups,
          batchDeleteSelectedBackups,
          clearAllServerBackups,
          fetchServerBackups,
          saveBackupSettingsHandler,
          createServerBackupNow,
          restoreServerBackup,
          deleteServerBackup,
          converterForm,
          converting,
          convertResult,
          converterTargetFormats,
          generatedConvertApiUrl,
          loadCurrentAggregatedIntoConverter,
          executeConversion,
          importConvertedClient,
          downloadConvertedConfig,
          downloadServerBackup,
          formatFileSize
        };
      }
    });

    app.mount('#app');
