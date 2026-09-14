const { createApp, ref, computed, onMounted, nextTick, watch } = Vue;

    const apiFetch = (resource, options = {}) => {
      const headers = new Headers(options.headers || {});
      // Browser authentication is carried only by the HttpOnly session cookie.
      headers.delete('Authorization');
      return window.fetch(resource, { ...options, headers, credentials: 'same-origin' });
    };

    const generateClientId = (prefix) => {
      const bytes = crypto.getRandomValues(new Uint8Array(16));
      const randomPart = Array.from(bytes, value => value.toString(16).padStart(2, '0')).join('');
      return `${prefix}_${randomPart}`;
    };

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

      // 兜底策略：精准识别 MATCH 规则
      let fallbackRule = 'DIRECT';
      if (/MATCH\s*,\s*(\$\{targetProxyName\}|Proxy|PROXY|PROXIES|节点|🚀|选择)/i.test(code)) {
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
      let enableNoResolve = false;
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
      const enableAdBlock = /🛑 广告拦截/i.test(code) || /REJECT/i.test(code);
      const enableFinalGroup = /🐟 漏网之鱼/i.test(code);
      const enableLoyalsoldier = /Loyalsoldier/i.test(code) || /RULE-SET\s*,\s*proxy/i.test(code);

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
      render: window.SubHubRuleSectionRender,
      setup(props, { emit }) {
        const inputVal = ref('');
        const searchQuery = ref('');

        const filteredItems = computed(() => {
          if (!props.items) return [];
          if (!searchQuery.value.trim()) return props.items;
          const q = searchQuery.value.toLowerCase().trim();
          return props.items.filter(i => i.toLowerCase().includes(q));
        });

        const validateItem = (val) => {
          if (!val) return false;
          if (props.ruleType === 'domain') {
            return /^[a-zA-Z0-9_\u4e00-\u9fa5\.\-]+$/.test(val);
          }
          if (props.ruleType === 'ip') {
            return /^[0-9\.\:\/]+$/.test(val);
          }
          return true;
        };

        const addItems = () => {
          const raw = inputVal.value;
          if (!raw || !props.items) return;

          const tokens = raw.split(/[\r\n, ]+/).map(s => s.trim()).filter(Boolean);
          let addedCount = 0;

          tokens.forEach(tok => {
            if (validateItem(tok) && !props.items.includes(tok)) {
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

        return { inputVal, searchQuery, filteredItems, addItems, removeItem };
      }
    };

    const app = createApp({
      render: window.SubHubRender,
      components: { RuleSectionCard },
      setup() {
        const savedIsGuest = localStorage.getItem('subhub_is_guest') === 'true';
        let savedUser = { username: '', role: 'user', isGuest: false };
        if (savedIsGuest) {
          savedUser = { username: '本地访客', role: 'guest', isGuest: true };
        }

        const isLoggedIn = ref(savedIsGuest);
        const currentUser = ref(savedUser);
        const storageMode = ref(savedIsGuest ? 'local' : 'cloud');
        const isGuest = ref(savedIsGuest);
        const purgingCloud = ref(false);
        const showPromoteModal = ref(false);
        const showBoundaryModal = ref(false);
        const promoteForm = ref({ username: '', password: '', confirmPassword: '' });
        const compilingLocalTarget = ref('');
        const authMode = ref('login'); // 'login' | 'register'
        const usernameInput = ref('');
        const passwordInput = ref('');
        const registerPasswordConfirm = ref('');
        const loading = ref(false);
        const saving = ref(false);
        const activeTab = ref('subs'); // Default to Subs tab
        const proxyTab = ref('domain');  // 'domain' | 'keyword' | 'ip' | 'process'
        const directTab = ref('domain'); // 'domain' | 'keyword' | 'ip' | 'process'
        const showDnsConfig = ref(false);
        const showCoreConfig = ref(false);
        const showExtraSubFormats = ref(false);
        const clientCategory = ref('rules'); // 'rules' | 'subs' | 'faq'
        const clientRulesSubTab = ref('verge'); // 'verge' | 'mihomo_party' | 'stash'
        const clientSubsSubTab = ref('clash'); // 'clash' | 'shadowrocket' | 'singbox' | 'surge'
        const isDirty = ref(false);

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
          if (currentUser.value.isGuest) return;
          if (activeInspectSubId.value === sub.id) {
            activeInspectSubId.value = null;
            inspectNodesList.value = [];
            return;
          }
          activeInspectSubId.value = sub.id;
          inspectLoading.value = true;
          inspectNodesList.value = [];
          try {
            const res = await apiFetch(`/api/subscriptions/${encodeURIComponent(sub.id)}/nodes`, {
              headers: {
                'X-Config-Revision': String(config.value.revision)
              }
            });
            const data = await readJsonResponse(res);
            if (res.ok && data.nodes) {
              inspectNodesList.value = data.nodes;
              if (data.revision !== undefined) config.value.revision = data.revision;
              if (data.subscription) {
                Object.assign(sub, data.subscription);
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
          currentVersion: '2.6.0',
          latestVersion: '2.6.0',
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
        const showVersionModal = ref(false);
        const expandedVersions = ref({});

        const toggleVersionDetails = (ver) => {
          expandedVersions.value[ver] = !expandedVersions.value[ver];
        };

        const getVersionHighlights = (v) => {
          if (!v) return [];
          const isGeneric = (list) => {
            if (!list || !list.length) return true;
            if (list.length === 2 && list[0].includes('官方 GitHub') && list[1].includes('点击右侧升级')) return true;
            return false;
          };

          if (v.highlights && v.highlights.length && !isGeneric(v.highlights)) {
            return v.highlights;
          }

          // Dynamically extract from changelogZh bullets
          if (v.changelogZh) {
            const lines = v.changelogZh.split('\n');
            const extracted = [];
            for (const l of lines) {
              const trim = l.trim();
              if (trim.startsWith('- ') || trim.startsWith('* ')) {
                const bullet = trim.replace(/^[-*]\s+/, '').trim();
                const clean = bullet.replace(/\*\*(.*?)\*\*/g, '$1').trim();
                if (clean && !clean.includes('点击右侧升级按钮') && extracted.length < 6) {
                  extracted.push(clean);
                }
              }
            }
            if (extracted.length > 0) return extracted;
          }

          return v.highlights || [];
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
          html = html.replace(/^[-*] (.*$)/gim, '<div class="flex items-start gap-1.5 my-1 text-slate-300"><span class="text-cyan-400 font-bold shrink-0">•</span><span>$1</span></div>');

          return html;
        };

        const openVersionModal = () => {
          showVersionModal.value = true;
          if (!versionInfo.value.checked) {
            fetchVersionInfo(false, true);
          }
        };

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
          allowRegistration: false
        });

        // Universal SubConverter 订阅转换状态
        const converterForm = ref({
          url: '',
          target: 'clash',
          emoji: true,
          udp: true,
          skipCertVerify: false,
          preserveUserInfo: true,
          include: '',
          exclude: ''
        });
        const converting = ref(false);
        const convertResult = ref(null);

        const converterTargetFormats = [
          { key: 'clash', icon: '🌟', title: 'Clash / Mihomo', desc: '完整聚合 YAML (含分流与DNS)' },
          { key: 'clash_proxies', icon: '⚡', title: 'Clash 节点列表', desc: '仅生成 proxies: 纯节点片段' },
          { key: 'singbox', icon: '📦', title: 'Sing-Box', desc: '当前 JSON 格式 (v1.14+)' },
          { key: 'base64', icon: '🚀', title: 'Shadowrocket', desc: '小火箭 / V2Ray Base64 订阅' },
          { key: 'surge', icon: '⚡', title: 'Surge', desc: 'Surge 4/5 代理与分流配置' },
          { key: 'loon', icon: '🎈', title: 'Loon', desc: 'Loon 代理与分流配置' },
          { key: 'quanx', icon: '🔮', title: 'Quantumult X', desc: 'Quantumult X 配置文件' },
          { key: 'raw', icon: '📋', title: '纯节点明文', desc: '单行输出 vless/vmess/ss 原始链接' }
        ];

        const passwordValidationError = (password) => {
          const byteLength = new TextEncoder().encode(password || '').length;
          if (byteLength < 12) return '密码至少需要 12 个字节';
          if (byteLength > 72) return '密码不能超过 72 个字节';
          return '';
        };

        let editorInstance = null;
        let updatingEditorProgrammatically = false;

        const createDefaultConfig = () => ({
          schemaVersion: 1,
          revision: 0,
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
          latencyTimeoutMs: 2000,
          customRenameRules: [],
          autoTestScope: 'all',
          autoTestRegions: ['HK', 'JP', 'SG', 'US'],
          autoTestIncludeKeywords: null,
          autoTestExcludeKeywords: null,
          excludedAutoTestNodes: [],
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
        const config = ref(createDefaultConfig());

        const hasExactKeys = (value, expectedKeys) => {
          if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
          const actualKeys = Object.keys(value);
          return actualKeys.length === expectedKeys.length && expectedKeys.every(key => Object.hasOwn(value, key));
        };

        const userConfigKeys = Object.keys(createDefaultConfig());
        const subscriptionKeys = [
          'id', 'name', 'url', 'prefix', 'defaultRegion', 'customExpire', 'enabled',
          'autoRefreshInterval', 'status', 'error', 'nodesCount', 'sourceType', 'userInfo', 'updatedAt'
        ];
        const renameRuleKeys = ['search', 'replace', 'isRegex', 'enabled'];
        const isCurrentUserConfig = (value) => Boolean(
          hasExactKeys(value, userConfigKeys) &&
          value.schemaVersion === 1 &&
          Array.isArray(value.subscriptions) &&
          value.subscriptions.every(subscription => hasExactKeys(subscription, subscriptionKeys)) &&
          Array.isArray(value.customRenameRules) &&
          value.customRenameRules.every(rule => hasExactKeys(rule, renameRuleKeys))
        );

        const isCurrentSystemSnapshot = (value) => Boolean(
          value &&
          !Array.isArray(value) &&
          value.schemaVersion === 1 &&
          typeof value.version === 'string' && value.version.length > 0 &&
          typeof value.exportedAt === 'string' && !Number.isNaN(Date.parse(value.exportedAt)) &&
          typeof value.exportedBy === 'string' && value.exportedBy.length > 0 &&
          ['export', 'manual', 'auto'].includes(value.trigger) &&
          Array.isArray(value.users) &&
          Number.isInteger(value.usersCount) && value.usersCount === value.users.length &&
          value.configs && typeof value.configs === 'object' && !Array.isArray(value.configs)
        );

        // 节点重命名与国旗注入实时测试器
        const testSampleNodeName = ref('香港 01 专线 (1.5x)');
        const testSampleServerHost = ref('1.1.1.1');

        // 服务端连通性与延迟测速状态
        const healthTesting = ref(false);
        const healthResults = ref(null);

        const runNodeHealthCheck = async () => {
          healthTesting.value = true;
          try {
            const res = await apiFetch('/api/nodes/health', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
              },
              body: JSON.stringify({
                timeoutMs: config.value.latencyTimeoutMs || 2000,
                config: currentUser.value.isGuest ? config.value : null
              })
            });
            const data = await readJsonResponse(res);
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

        // 订阅源列表排序：启用的订阅排在前面，停用的排在末尾
        const sortedSubscriptions = computed(() => {
          if (!config.value || !config.value.subscriptions) return [];
          return [...config.value.subscriptions].sort((a, b) => {
            const aEnabled = a.enabled !== false ? 1 : 0;
            const bEnabled = b.enabled !== false ? 1 : 0;
            return bEnabled - aEnabled;
          });
        });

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

        const REGION_FLAGS_DICT = [
          { flag: '🇭🇰', regex: /(香港|hong\s*kong|🇭🇰|(?:^|[^a-z])(?:hk|hkg|hkt|hkbn)(?:[^a-z]|$))/i },
          { flag: '🇹🇼', regex: /(台湾|taiwan|tpe|hsinchu|🇹🇼|(?:^|[^a-z])(?:tw|twn)(?:[^a-z]|$))/i },
          { flag: '🇯🇵', regex: /(日本|japan|tokyo|osaka|东京|大阪|🇯🇵|(?:^|[^a-z])(?:jp|jpn|nrt|hnd|kix)(?:[^a-z]|$))/i },
          { flag: '🇸🇬', regex: /(新加坡|singapore|狮城|🇸🇬|(?:^|[^a-z])(?:sg|sgp|sin)(?:[^a-z]|$))/i },
          { flag: '🇺🇸', regex: /(美国|united\s*states|洛杉矶|圣何塞|西雅图|纽约|芝加哥|硅谷|波特兰|达拉斯|亚特兰大|🇺🇸|(?:^|[^a-z])(?:us|usa|lax|sfo|nyc|sjc|iad|ord|sea|pdx|dfw|atl|ewr)(?:[^a-z]|$))/i },
          { flag: '🇰🇷', regex: /(韩国|korea|seoul|首尔|仁川|🇰🇷|(?:^|[^a-z])(?:kr|kor|sel|icn)(?:[^a-z]|$))/i },
          { flag: '🇬🇧', regex: /(英国|united\s*kingdom|london|伦敦|🇬🇧|(?:^|[^a-z])(?:uk|gb|gbr|lhr)(?:[^a-z]|$))/i },
          { flag: '🇩🇪', regex: /(德国|germany|frankfurt|法兰克福|柏林|🇩🇪|(?:^|[^a-z])(?:de|deu|fra)(?:[^a-z]|$))/i },
          { flag: '🇫🇷', regex: /(法国|france|paris|巴黎|🇫🇷|(?:^|[^a-z])(?:fr|cdg)(?:[^a-z]|$))/i },
          { flag: '🇨🇦', regex: /(加拿大|canada|toronto|vancouver|多伦多|温哥华|🇨🇦|(?:^|[^a-z])(?:ca|can|yyz|yvr)(?:[^a-z]|$))/i },
          { flag: '🇦🇺', regex: /(澳大利亚|澳洲|australia|sydney|melbourne|悉尼|墨尔本|🇦🇺|(?:^|[^a-z])(?:au|aus|syd|mel)(?:[^a-z]|$))/i },
          { flag: '🇷🇺', regex: /(俄罗斯|russia|moscow|莫斯科|圣彼得堡|🇷🇺|(?:^|[^a-z])(?:ru|svo|dme)(?:[^a-z]|$))/i },
          { flag: '🇮🇳', regex: /(印度|india|delhi|mumbai|孟买|德里|🇮🇳|(?:^|[^a-z])(?:in|ind|bom|del)(?:[^a-z]|$))/i },
          { flag: '🇹🇭', regex: /(泰国|thailand|bangkok|曼谷|🇹🇭|(?:^|[^a-z])(?:th|tha|bkk)(?:[^a-z]|$))/i },
          { flag: '🇻🇳', regex: /(越南|vietnam|hanoi|河内|胡志明|🇻🇳|(?:^|[^a-z])(?:vn|vnm|sgn)(?:[^a-z]|$))/i },
          { flag: '🇲🇾', regex: /(马来西亚|malaysia|kuala|吉隆坡|大马|🇲🇾|(?:^|[^a-z])(?:my|mys|kul)(?:[^a-z]|$))/i },
          { flag: '🇵🇭', regex: /(菲律宾|philippines|manila|马尼拉|🇵🇭|(?:^|[^a-z])(?:ph|phl|mnl)(?:[^a-z]|$))/i },
          { flag: '🇹🇷', regex: /(土耳其|turkey|istanbul|伊斯坦布尔|🇹🇷|(?:^|[^a-z])(?:tr|tur|ist)(?:[^a-z]|$))/i },
          { flag: '🇦🇷', regex: /(阿根廷|argentina|🇦🇷|(?:^|[^a-z])(?:ar|arg|eze)(?:[^a-z]|$))/i },
          { flag: '🇧🇷', regex: /(巴西|brazil|sao\s*paulo|圣保罗|🇧🇷|(?:^|[^a-z])(?:br|bra|gru)(?:[^a-z]|$))/i },
          { flag: '🇳🇱', regex: /(荷兰|netherlands|amsterdam|阿姆斯特丹|🇳🇱|(?:^|[^a-z])(?:nl|nld|ams)(?:[^a-z]|$))/i },
          { flag: '🇨🇭', regex: /(瑞士|switzerland|zurich|苏黎世|🇨🇭|(?:^|[^a-z])(?:ch|che|zrh)(?:[^a-z]|$))/i },
          { flag: '🇸🇪', regex: /(瑞典|sweden|stockholm|斯德哥尔摩|🇸🇪|(?:^|[^a-z])(?:se|swe|arn)(?:[^a-z]|$))/i },
          { flag: '🇮🇹', regex: /(意大利|italy|milan|rome|米兰|罗马|🇮🇹|(?:^|[^a-z])(?:it|ita|mxp|fco)(?:[^a-z]|$))/i },
          { flag: '🇪🇸', regex: /(西班牙|spain|madrid|barcelona|马德里|巴塞罗那|🇪🇸|(?:^|[^a-z])(?:es|esp|mad)(?:[^a-z]|$))/i },
          { flag: '🇦🇪', regex: /(阿联酋|迪拜|dubai|🇦🇪|(?:^|[^a-z])(?:ae|uae|are|dxb)(?:[^a-z]|$))/i }
        ];

        const FLAG_EMOJI_REGEX = /^[\uD83C][\uDDE6-\uDDFF][\uD83C][\uDDE6-\uDDFF]/;
        const ANY_FLAG_EMOJI_REGEX = /[\uD83C][\uDDE6-\uDDFF][\uD83C][\uDDE6-\uDDFF]/g;

        const previewRenamedResult = computed(() => {
          let name = (testSampleNodeName.value || '').trim();
          let server = (testSampleServerHost.value || '').trim();
          if (!name) return '';

          if (config.value.enableCleanAdAndRate !== false) {
            name = name.replace(/[(（\[【\s]*(?:[xX*×]\s*\d+(?:\.\d+)?|\d+(?:\.\d+)?\s*(?:倍率?|[xX*×]))[)）\]】\s]*/g, ' ');
            name = name.replace(/[(（\[【\s]*(?:剩余流量|已用流量|到期时间|剩余|到期)[\s:：]*[^\s,|)）\]】]+[)）\]】\s]*/gi, ' ');
            name = name.replace(/[(（\[【\s]*(?:官网地址|官方网站|最新地址|官网|发布页)[\s:：]*[a-zA-Z0-9_\-\.\:\/]+[)）\]】\s]*/gi, ' ');
            name = name.replace(/[(（\[【]\s*[)）\]】]/g, ' ');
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
            if (!FLAG_EMOJI_REGEX.test(name)) {
              let matchedFlag = null;

              // 1. Name keywords
              for (const reg of REGION_FLAGS_DICT) {
                if (reg.regex.test(name)) {
                  matchedFlag = reg.flag;
                  break;
                }
              }

              // 2. Server domain keywords
              if (!matchedFlag && config.value.enableGeoIpLookup !== false && server) {
                for (const reg of REGION_FLAGS_DICT) {
                  if (reg.regex.test(server)) {
                    matchedFlag = reg.flag;
                    break;
                  }
                }
              }

              if (matchedFlag) {
                name = name.replace(ANY_FLAG_EMOJI_REGEX, '').trim();
                name = `${matchedFlag} ${name}`;
              }
            }
          }

          return name;
        });

        const markDirty = () => { isDirty.value = true; };

        const toast = ref({ show: false, message: '', type: 'success' });
        const showToast = (message, type = 'success') => {
          toast.value = { show: true, message, type };
          setTimeout(() => { toast.value.show = false; }, 3200);
        };

        const readJsonResponse = async (response) => {
          const body = await response.text();
          if (!body) return {};
          try {
            return JSON.parse(body);
          } catch {
            const concise = body.replace(/\s+/g, ' ').trim().slice(0, 500);
            return { error: concise || `HTTP ${response.status}` };
          }
        };

        const publicOrigin = computed(() => {
          return window.location.origin;
        });

        const smartSubUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/sub?token=${config.value.subscriptionToken}`;
        });

        const clashYamlUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/clash.yaml?token=${config.value.subscriptionToken}`;
        });

        const base64Url = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/base64?token=${config.value.subscriptionToken}`;
        });

        const singBoxUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/sing-box.json?token=${config.value.subscriptionToken}`;
        });

        const surgeUrl = computed(() => {
          const origin = publicOrigin.value;
          return `${origin}/api/surge.list?token=${config.value.subscriptionToken}`;
        });

        const isTokenExpired = computed(() => {
          if (!config.value.tokenExpiresAt) return false;
          return Date.now() > new Date(config.value.tokenExpiresAt).getTime();
        });

        // 汇总流量统计
        const totalTrafficStats = computed(() => {
          let upload = 0, download = 0, total = 0, earliestExpire = null, totalNodes = 0;
          const subs = config.value.subscriptions || [];

          subs.forEach(s => {
            if (s.enabled !== false) {
              totalNodes += (s.nodesCount || 0);
              if (s.userInfo) {
                upload += (s.userInfo.upload || 0);
                download += (s.userInfo.download || 0);
                total += (s.userInfo.total || 0);
              }
              let expMs = null;
              if (s.customExpire) {
                expMs = new Date(s.customExpire + 'T23:59:59').getTime();
              } else if (s.userInfo && s.userInfo.expire && s.userInfo.expire > 0) {
                expMs = s.userInfo.expire;
              }
              if (expMs && expMs > 0) {
                if (!earliestExpire || expMs < earliestExpire) {
                  earliestExpire = expMs;
                }
              }
            }
          });

          const used = upload + download;
          const remaining = total > 0 ? Math.max(0, total - used) : 0;
          const percentUsed = total > 0 ? Math.min(100, Math.round((used / total) * 100)) : 0;

          return { upload, download, used, total, remaining, percentUsed, earliestExpire, totalNodes };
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

        const copyClashUrl = () => {
          copyTextToClipboard(clashYamlUrl.value, '🌟 完整 Clash YAML 聚合直链已复制！');
        };

        const copyBase64Url = () => {
          copyTextToClipboard(base64Url.value, '🔗 Base64 单节点订阅链接已复制 (小火箭 / V2Ray 通用)！');
        };

        const copySingBoxUrl = () => {
          copyTextToClipboard(singBoxUrl.value, '📦 Sing-Box JSON 订阅直链已复制！');
        };

        const copySurgeUrl = () => {
          copyTextToClipboard(surgeUrl.value, '⚡ Surge 代理列表直链已复制！');
        };

        const copyCode = (code) => {
          const target = (typeof code === 'string' && code) ? code : (editorInstance ? editorInstance.getValue() : '');
          copyTextToClipboard(target, '源码/配置已复制到剪贴板！');
        };

        // Universal SubConverter 订阅转换计算属性与操作
        const converterDirectUrlEligible = computed(() => {
          const input = converterForm.value.url.trim();
          if (!input || input.length > 1500) return false;
          const sources = input.split(/\r?\n|\|/).map(value => value.trim()).filter(Boolean);
          return sources.length > 0 && sources.every(source => /^(https?|vless|vmess|trojan|ss|hysteria2|hy2|tuic):\/\//.test(source));
        });

        const generatedConvertApiUrl = computed(() => {
          if (!converterDirectUrlEligible.value) return '';
          const origin = publicOrigin.value || window.location.origin;
          const params = new URLSearchParams();
          params.set('url', converterForm.value.url.trim());
          if (converterForm.value.target) params.set('target', converterForm.value.target);
          if (!converterForm.value.emoji) params.set('emoji', 'false');
          if (!converterForm.value.udp) params.set('udp', 'false');
          if (converterForm.value.skipCertVerify) params.set('skip_cert_verify', 'true');
          params.set('preserve_user_info', String(converterForm.value.preserveUserInfo));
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
            const res = await apiFetch('/api/convert/preview', {
              method: 'POST',
              headers: reqHeaders,
              body: JSON.stringify({
                url: converterForm.value.url,
                target: converterForm.value.target,
                emoji: converterForm.value.emoji,
                udp: converterForm.value.udp,
                skip_cert_verify: converterForm.value.skipCertVerify,
                preserve_user_info: converterForm.value.preserveUserInfo,
                include: converterForm.value.include,
                exclude: converterForm.value.exclude
              })
            });
            const data = await readJsonResponse(res);
            if (res.ok) {
              convertResult.value = data;
              const skipped = data.skippedNodes || 0;
              showToast(skipped > 0
                ? `转换完成：输出 ${data.nodesCount} 个节点，因目标格式不兼容跳过 ${skipped} 个`
                : `转换成功！共输出 ${data.nodesCount} 个有效代理节点`, skipped > 0 ? 'warning' : 'success');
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
          if (currentUser.value.isGuest) return;
          if (!subForm.value.url) return showToast('请输入订阅 URL', 'error');
          subtTesting.value = true;
          subTestResult.value = null;
          try {
            const res = await apiFetch('/api/subscriptions/test', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
              },
              body: JSON.stringify({
                url: subForm.value.url,
                prefix: subForm.value.prefix || null
              })
            });
            const data = await readJsonResponse(res);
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
            const res = await apiFetch(`/api/subscriptions/refresh?id=${encodeURIComponent(sub.id)}`, {
              method: 'POST',
              headers: {
                'X-Config-Revision': String(config.value.revision)
              }
            });
            const data = await readJsonResponse(res);
            if (res.ok) {
              config.value.subscriptions = data.subscriptions;
              if (data.revision !== undefined) config.value.revision = data.revision;
              const target = (data.subscriptions || []).find(s => s.id === sub.id || s.url === sub.url);
              if (target && target.status === 'error') {
                showToast(`【${sub.name}】同步失败: ${target.error || '上游响应异常'}`, 'error');
              } else {
                showToast(`【${sub.name}】同步成功，获取到 ${target?.nodesCount || 0} 个节点！`);
              }
            } else {
              showToast(data.error || `【${sub.name}】同步失败`, 'error');
            }
          } catch {
            showToast('刷新失败', 'error');
          }
        };

        const saveSubForm = async () => {
          if (!config.value.subscriptions) config.value.subscriptions = [];
          const name = subForm.value.name.trim();
          const url = subForm.value.url.trim();
          if (!name) return showToast('请输入订阅名称', 'error');
          if (!url) return showToast('请输入订阅 URL', 'error');

          const previousSubscriptions = JSON.parse(JSON.stringify(config.value.subscriptions));
          const wasDirty = isDirty.value;

          if (subForm.value.id) {
            const idx = config.value.subscriptions.findIndex(s => s.id === subForm.value.id);
            if (idx === -1) return showToast('订阅源已不存在，请刷新后重试', 'error');
            config.value.subscriptions[idx] = {
              ...config.value.subscriptions[idx],
              name,
              url,
              prefix: subForm.value.prefix.trim() || null,
              defaultRegion: subForm.value.defaultRegion || null,
              customExpire: subForm.value.customExpire || null,
              enabled: subForm.value.enabled !== false,
              autoRefreshInterval: subForm.value.autoRefreshInterval !== undefined ? subForm.value.autoRefreshInterval : 60,
              sourceType: subTestResult.value?.sourceType || config.value.subscriptions[idx].sourceType || null,
              status: subTestResult.value ? (subTestResult.value.nodesCount > 0 ? 'online' : 'error') : config.value.subscriptions[idx].status,
              error: subTestResult.value?.error || null
            };
            if (subTestResult.value?.nodesCount !== undefined) {
              config.value.subscriptions[idx].nodesCount = subTestResult.value.nodesCount;
            }
            if (subTestResult.value?.userInfo) {
              config.value.subscriptions[idx].userInfo = subTestResult.value.userInfo;
            }
          } else {
            const newSub = {
              id: generateClientId('sub'),
              name,
              url,
              prefix: subForm.value.prefix.trim() || null,
              defaultRegion: subForm.value.defaultRegion || null,
              customExpire: subForm.value.customExpire || null,
              enabled: subForm.value.enabled !== false,
              autoRefreshInterval: subForm.value.autoRefreshInterval !== undefined ? subForm.value.autoRefreshInterval : 60,
              nodesCount: subTestResult.value?.nodesCount || 0,
              userInfo: subTestResult.value?.userInfo || null,
              sourceType: subTestResult.value?.sourceType || null,
              updatedAt: new Date().toISOString(),
              status: subTestResult.value ? (subTestResult.value.nodesCount > 0 ? 'online' : 'error') : 'online',
              error: subTestResult.value?.error || null
            };
            config.value.subscriptions.push(newSub);
          }

          markDirty();
          const ok = await saveConfig(true);
          if (ok) {
            showSubModal.value = false;
            showToast('✅ 订阅源已成功保存并持久化生效！');
          } else {
            config.value.subscriptions = previousSubscriptions;
            isDirty.value = wasDirty;
          }
        };

        const deleteSub = async (id) => {
          if (!confirm('确定删除此订阅源吗？')) return;
          const previousSubscriptions = config.value.subscriptions;
          const wasDirty = isDirty.value;
          config.value.subscriptions = config.value.subscriptions.filter(s => s.id !== id);
          markDirty();
          const ok = await saveConfig(true);
          if (ok) {
            showToast('✅ 订阅源已删除并同步保存！');
          } else {
            config.value.subscriptions = previousSubscriptions;
            isDirty.value = wasDirty;
          }
        };

        const toggleSubEnabled = async (sub) => {
          const wasDirty = isDirty.value;
          markDirty();
          const ok = await saveConfig(true);
          if (ok) {
            showToast(`已${sub.enabled ? '启用' : '停用'}订阅【${sub.name}】并保存`);
          } else {
            sub.enabled = !sub.enabled;
            isDirty.value = wasDirty;
          }
        };

        const refreshAllSubs = async () => {
          if (currentUser.value.isGuest) return;
          refreshingSubs.value = true;
          try {
            const res = await apiFetch('/api/subscriptions/refresh', {
              method: 'POST',
              headers: {
                'X-Config-Revision': String(config.value.revision)
              }
            });
            const data = await readJsonResponse(res);
            if (res.ok) {
              config.value.subscriptions = data.subscriptions;
              if (data.revision !== undefined) config.value.revision = data.revision;
              if ((data.failed || 0) > 0) {
                showToast(`刷新完成：${data.succeeded || 0} 个成功，${data.failed} 个失败`, 'warning');
              } else {
                showToast((data.succeeded || 0) > 0 ? '全部已启用订阅源同步成功！' : '当前没有需要刷新的已启用订阅源');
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

        // 免登录进入浏览器本地工作台
        const enterGuestOfflineMode = async () => {
          isGuest.value = true;
          storageMode.value = 'local';
          localStorage.setItem('subhub_is_guest', 'true');
          currentUser.value = { username: '本地访客', role: 'guest', isGuest: true };
          isLoggedIn.value = true;
          showToast('已进入浏览器本地工作台；配置只在本浏览器持久化。');
          await loadConfig();
        };

        // 登录
        const login = async () => {
          loading.value = true;
          try {
            const res = await apiFetch('/api/login', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({
                username: usernameInput.value.trim(),
                password: passwordInput.value
              })
            });
            const data = await readJsonResponse(res);
            if (res.ok && data.success) {
              currentUser.value = { username: data.username, role: data.role, isGuest: false };
              isGuest.value = false;
              storageMode.value = 'cloud';
              localStorage.removeItem('subhub_is_guest');
              passwordInput.value = '';
              if (!await loadConfig()) {
                await logout();
                return;
              }
              showToast(`欢迎回来，${data.username}！`);
              if (data.role === 'admin') {
                loadAdminUsers();
                loadSystemSettings();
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
          const passwordError = passwordValidationError(passwordInput.value);
          if (passwordError) return showToast(passwordError, 'error');
          if (passwordInput.value !== registerPasswordConfirm.value) {
            return showToast('两次输入的密码不一致', 'error');
          }
          loading.value = true;
          try {
            const res = await apiFetch('/api/register', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({
                username: usernameInput.value.trim(),
                password: passwordInput.value
              })
            });
            const data = await readJsonResponse(res);
            if (res.ok && data.success) {
              currentUser.value = { username: data.username, role: data.role, isGuest: false };
              isGuest.value = false;
              storageMode.value = 'cloud';
              localStorage.removeItem('subhub_is_guest');
              passwordInput.value = '';
              registerPasswordConfirm.value = '';
              if (!await loadConfig()) {
                await logout();
                return;
              }
              showToast('🎉 注册成功！已为您分配专属独立空间！');
            } else {
              showToast(data.error || '注册失败', 'error');
            }
          } catch (e) {
            showToast('网络错误，注册请求失败', 'error');
          } finally {
            loading.value = false;
          }
        };

        // 登出 / 退出浏览器本地工作台
        const logout = async () => {
          if (!currentUser.value.isGuest) {
            try {
              await apiFetch('/api/logout', {
                method: 'POST',
                headers: {}
              });
            } catch {}
          }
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

        // 访客使用浏览器存储，登录账号始终使用服务器存储。
        const loadConfig = async () => {
          if (currentUser.value.isGuest) {
            const key = getLocalStorageKey();
            const localRaw = localStorage.getItem(key);
            let parsed = {};
            if (localRaw) {
              try {
                const candidate = JSON.parse(localRaw);
                if (isCurrentUserConfig(candidate)) parsed = candidate;
                else localStorage.removeItem(key);
              } catch {
                localStorage.removeItem(key);
              }
            }
            config.value = Object.keys(parsed).length > 0 ? parsed : createDefaultConfig();
            config.value.subscriptionToken = 'local_offline_token';
            isLoggedIn.value = true;
            isDirty.value = false;
            await updateEditorContent();
            return true;
          }

          // 云端托管模式
          try {
            const res = await apiFetch('/api/config', {
              headers: {}
            });
            if (res.ok) {
              const data = await readJsonResponse(res);
              config.value = data;
              isLoggedIn.value = true;
              isDirty.value = false;
              if (config.value.tokenExpiresAt) {
                tokenExpiryInput.value = formatDate(config.value.tokenExpiresAt);
              } else {
                tokenExpiryInput.value = '';
              }
              await updateEditorContent();
              return true;
            } else if (res.status === 401 || res.status === 403) {
              await logout();
            } else {
              const data = await readJsonResponse(res);
              showToast(data.error || '服务器配置加载失败', 'error');
            }
          } catch (e) {
            console.warn('loadConfig network/abort note:', e);
            showToast('无法加载服务器配置，已阻止进入编辑界面', 'error');
          }
          return false;
        };

        // 放弃未保存修改并还原至上次保存的配置
        const discardUnsavedChanges = async () => {
          if (!confirm('确定放弃当前所有未保存的修改，还原至上次保存的设置吗？')) return;
          if (await loadConfig()) {
            showToast('已成功还原至修改前设置！');
          }
        };

        // 访客使用浏览器存储，登录账号始终保存到服务器。
        const saveConfig = async (silent = false) => {
          saving.value = true;
          try {
            if (config.value.mode === 'custom' && editorInstance) {
              config.value.customScript = editorInstance.getValue();
            }

            if (currentUser.value.isGuest) {
              const validationResponse = await apiFetch('/api/preview', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(config.value)
              });
              if (!validationResponse.ok) {
                const validation = await readJsonResponse(validationResponse);
                showToast(validation.error || '本地配置未通过校验', 'error');
                return false;
              }
              const key = getLocalStorageKey();
              localStorage.setItem(key, JSON.stringify(config.value));
              isDirty.value = false;
              if (!silent) {
                showToast('本地配置已保存至浏览器 LocalStorage；未写入服务器账号配置。');
              }
              await updateEditorContent();
              return true;
            }

            const res = await apiFetch('/api/config', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
              },
              body: JSON.stringify(config.value)
            });
            const data = await readJsonResponse(res);
            if (res.ok) {
              if (data.revision !== undefined) config.value.revision = data.revision;
              isDirty.value = false;
              if (!silent) {
                showToast('配置已发布！订阅直链即刻生效');
              }
              await updateEditorContent();
              return true;
            } else {
              isDirty.value = true;
              showToast(data.error || '保存失败', 'error');
              return false;
            }
          } catch (e) {
            isDirty.value = true;
            showToast('网络错误，保存失败', 'error');
            return false;
          } finally {
            saving.value = false;
          }
        };

        // 浏览器本地模式：由服务端即时编译并下载客户端配置文件
        const downloadLocalCompiled = async (target) => {
          compilingLocalTarget.value = target;
          try {
            const res = await apiFetch('/api/public/compile-transient', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({
                config: config.value,
                target,
                clientUa: navigator.userAgent
              })
            });
            const data = await readJsonResponse(res);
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

        // 重置当前账号的服务器配置，不影响账号和其他租户。
        const purgeCloudData = async () => {
          const username = currentUser.value.username || '当前账号';
          if (!confirm(`确认重置账号【${username}】的服务器配置？\n\n订阅、规则和现有 Token 将被全新默认配置替换，且无法撤销。账号本身与其他用户不受影响。`)) return;
          purgingCloud.value = true;
          try {
            const res = await apiFetch('/api/config/purge', {
              method: 'DELETE',
              headers: {
                'X-Config-Revision': String(config.value.revision)
              }
            });
            const data = await readJsonResponse(res);
            if (res.ok && data.success) {
              config.value = data.config;
              isDirty.value = false;
              await updateEditorContent();
              showToast('当前账号的服务器配置已重置。');
            } else if (res.status === 409) {
              const currentRevision = data.currentRevision !== undefined ? `（服务器版本 ${data.currentRevision}）` : '';
              showToast(`配置已被其他设备更新${currentRevision}，请先重新加载后再重置。`, 'error');
            } else {
              showToast(data.error || '重置失败', 'error');
            }
          } catch (e) {
            showToast('重置失败: ' + e.message, 'error');
          } finally {
            purgingCloud.value = false;
          }
        };

        // 访客一键升级为云端同步账号 (无缝继承本地配置)
        const promoteGuestToCloud = async () => {
          if (!promoteForm.value.username || !promoteForm.value.password) {
            return showToast('请填写新用户名和密码', 'error');
          }
          const passwordError = passwordValidationError(promoteForm.value.password);
          if (passwordError) return showToast(passwordError, 'error');
          if (promoteForm.value.password !== promoteForm.value.confirmPassword) {
            return showToast('两次输入的密码不一致', 'error');
          }
          loading.value = true;
          try {
            const res = await apiFetch('/api/register', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({
                username: promoteForm.value.username.trim(),
                password: promoteForm.value.password,
                initialConfig: config.value
              })
            });
            const data = await readJsonResponse(res);
            if (res.ok && data.success) {
              currentUser.value = { username: data.username, role: data.role, isGuest: false };
              storageMode.value = 'cloud';
              localStorage.removeItem('subhub_is_guest');
              isGuest.value = false;
              showPromoteModal.value = false;
              isLoggedIn.value = false;
              if (await loadConfig()) {
                localStorage.removeItem('subhub_guest_local_config');
                showToast('🎉 账号注册成功！当前本地配置已同步至服务器！');
              } else {
                await logout();
              }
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
        const regenerateToken = async () => {
          if (!confirm('重新生成 Token 后，所有旧订阅直链将立即失效，需更新客户端订阅，确认重置吗？')) return;
          try {
            const res = await apiFetch('/api/regenerate-token', {
              method: 'POST',
              headers: {
                'X-Config-Revision': String(config.value.revision)
              }
            });
            const data = await readJsonResponse(res);
            if (res.ok) {
              config.value.subscriptionToken = data.token;
              if (data.revision !== undefined) config.value.revision = data.revision;
              showToast('新 Token 已生成！');
            } else {
              showToast(data.error || 'Token 生成失败', 'error');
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
            const res = await apiFetch('/api/set-token-expiry', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'X-Config-Revision': String(config.value.revision)
              },
              body: JSON.stringify({ expiresAt: iso })
            });
            const data = await readJsonResponse(res);
            if (res.ok) {
              config.value.tokenExpiresAt = data.tokenExpiresAt;
              if (data.revision !== undefined) config.value.revision = data.revision;
              showToast('订阅有效期设置成功！');
            } else {
              showToast(data.error || '设置有效期失败', 'error');
            }
          } catch (e) {
            showToast('设置有效期失败', 'error');
          }
        };

        // 清除订阅有效期（永久有效）
        const clearTokenExpiry = async () => {
          try {
            const res = await apiFetch('/api/set-token-expiry', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
                'X-Config-Revision': String(config.value.revision)
              },
              body: JSON.stringify({ expiresAt: null })
            });
            const data = await readJsonResponse(res);
            if (res.ok) {
              config.value.tokenExpiresAt = null;
              if (data.revision !== undefined) config.value.revision = data.revision;
              tokenExpiryInput.value = '';
              showToast('已设为永久有效！');
            } else {
              showToast(data.error || '操作失败', 'error');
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
          const passwordError = passwordValidationError(pwdForm.value.newPassword);
          if (passwordError) {
            showToast(passwordError, 'error');
            return false;
          }
          if (pwdForm.value.newPassword !== pwdForm.value.confirmPassword) {
            showToast('两次输入的新密码不一致，请重新检查！', 'error');
            return false;
          }

          try {
            const res = await apiFetch('/api/change-password', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
              },
              body: JSON.stringify({
                oldPassword: pwdForm.value.oldPassword,
                newPassword: pwdForm.value.newPassword
              })
            });
            let data = {};
            try {
              data = await readJsonResponse(res);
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
          showToast('个人配置备份已导出！');
        };

        // 导入个人配置 JSON
        const importConfigJson = (event) => {
          const file = event.target.files[0];
          if (!file) return;
          if (file.size > 4 * 1024 * 1024) {
            event.target.value = '';
            return showToast('个人配置文件不能超过 4 MiB', 'error');
          }
          const reader = new FileReader();
          reader.onload = async (e) => {
            try {
              let imported = JSON.parse(e.target.result);
              // 当前系统快照可提取本账号配置，但不接受不完整或旧格式快照。
              if (imported && (Object.hasOwn(imported, 'users') || Object.hasOwn(imported, 'configs'))) {
                if (!isCurrentSystemSnapshot(imported)) {
                  return showToast('仅支持当前完整 schemaVersion 1 的 SubHub 系统快照', 'error');
                }
                const configEntry = Object.entries(imported.configs).find(
                  ([username]) => username.toLowerCase() === currentUser.value.username.toLowerCase()
                );
                const userCfg = configEntry?.[1];
                if (userCfg) {
                  imported = userCfg;
                  showToast('检测到全站系统快照，已为您自动提取该账号的配置！', 'success');
                } else {
                  return showToast('快照中未找到该账号配置，请前往【用户管理】使用系统快照还原', 'error');
                }
              }
              if (!isCurrentUserConfig(imported)) {
                return showToast('仅支持当前 schemaVersion 1 的个人配置文件', 'error');
              }
              const candidate = {
                ...imported,
                revision: config.value.revision,
                subscriptionToken: config.value.subscriptionToken,
                tokenExpiresAt: config.value.tokenExpiresAt
              };
              const validationResponse = await apiFetch('/api/preview', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(candidate)
              });
              if (!validationResponse.ok) {
                const validation = await readJsonResponse(validationResponse);
                return showToast(validation.error || '配置内容未通过服务器校验', 'error');
              }
              config.value = candidate;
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
            const res = await apiFetch('/api/admin/backup/export', {
              headers: {}
            });
            if (!res.ok) {
              const err = await readJsonResponse(res);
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
          if (file.size > 64 * 1024 * 1024) {
            event.target.value = '';
            return showToast('系统快照不能超过 64 MiB', 'error');
          }
          const reader = new FileReader();
          reader.onload = async (e) => {
            try {
              const snapshot = JSON.parse(e.target.result);
              if (!isCurrentSystemSnapshot(snapshot)) {
                return showToast('仅支持当前 schemaVersion 1 的 SubHub 全量快照', 'error');
              }

              const userCount = snapshot.users.length;
              const configCount = Object.keys(snapshot.configs).length;

              if (!confirm(`⚠️ 确认还原系统全量快照？\n\n快照详情：\n- 包含注册用户：${userCount} 个\n- 包含独立配置：${configCount} 份\n- 导出时间：${snapshot.exportedAt || '未知'}\n\n点击【确定】将完整替换当前账号与配置；成功后需要重新登录。`)) {
                return;
              }

              const res = await apiFetch('/api/admin/backup/restore', {
                method: 'POST',
                headers: {
                  'Content-Type': 'application/json',
                },
                body: JSON.stringify(snapshot)
              });

              const data = await readJsonResponse(res);
              if (res.ok) {
                await logout();
                showToast(data.message || '系统快照还原成功，请重新登录！');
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
          schema_version: 1,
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
          if (!confirm(`⚠️ 确认批量删除选中的【${selectedBackups.value.length}】份快照文件？删除后不可恢复！`)) return;
          batchDeletingBackups.value = true;
          try {
            const res = await apiFetch('/api/admin/backups/batch-delete', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json'
              },
              body: JSON.stringify({ filenames: selectedBackups.value })
            });
            const data = await readJsonResponse(res);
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
          if (!confirm(`🚨 危险操作：确认一键【清空全部 ${serverBackups.value.length} 份】服务器快照？\n\n清空后所有备份归档将被物理抹除且无法恢复！`)) return;
          batchDeletingBackups.value = true;
          try {
            const res = await apiFetch('/api/admin/backups/clear-all', {
              method: 'POST',
              headers: {}
            });
            const data = await readJsonResponse(res);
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
            const res = await apiFetch('/api/admin/backups', {
              headers: {}
            });
            if (res.ok) {
              const data = await readJsonResponse(res);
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
            const res = await apiFetch('/api/admin/backup/settings', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json'
              },
              body: JSON.stringify(backupSettings.value)
            });
            const data = await readJsonResponse(res);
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
            const res = await apiFetch('/api/admin/backup/create', {
              method: 'POST',
              headers: {}
            });
            const data = await readJsonResponse(res);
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
          if (!confirm(`⚠️ 确认从服务器端快照【${filename}】还原全站数据？\n\n还原后将立即加载该快照中的所有账号与配置！`)) {
            return;
          }
          try {
            const res = await apiFetch('/api/admin/backup/restore-file', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json'
              },
              body: JSON.stringify({ filename })
            });
            const data = await readJsonResponse(res);
            if (res.ok && data.success) {
              await logout();
              showToast('系统数据已成功从快照完整还原，请重新登录！');
            } else {
              showToast(data.error || '还原快照失败', 'error');
            }
          } catch (e) {
            showToast('还原快照异常: ' + e.message, 'error');
          }
        };

        const deleteServerBackup = async (filename) => {
          if (!confirm(`确定删除备份文件【${filename}】吗？删除后不可恢复。`)) return;
          try {
            const res = await apiFetch(`/api/admin/backups/${encodeURIComponent(filename)}`, {
              method: 'DELETE',
              headers: {}
            });
            const data = await readJsonResponse(res);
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
            const res = await apiFetch(`/api/admin/backups/download/${encodeURIComponent(filename)}`, {
              headers: {}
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
            const res = await apiFetch('/api/access-log', {
              headers: {}
            });
            if (res.ok) {
              logs.value = await readJsonResponse(res);
            }
          } catch {}
        };

        const clearLogs = async () => {
          if (!confirm('确定要清空所有日志记录吗？')) return;
          try {
            const res = await apiFetch('/api/access-log/clear', {
              method: 'POST',
              headers: {}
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
            const res = await apiFetch('/api/admin/users', {
              headers: {}
            });
            if (res.ok) {
              adminUsers.value = await readJsonResponse(res);
            } else {
              const err = await readJsonResponse(res).catch(() => ({}));
              showToast(err.error || '获取用户列表失败', 'error');
            }
          } catch (e) {
            console.error('Failed to load admin users:', e);
          } finally {
            loadingUsers.value = false;
          }
        };

        const createUser = async () => {
          const passwordError = passwordValidationError(newUser.value.password);
          if (passwordError) return showToast(passwordError, 'error');
          try {
            const res = await apiFetch('/api/admin/users', {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
              },
              body: JSON.stringify(newUser.value)
            });
            const data = await readJsonResponse(res);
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
          if (!confirm(`确定删除用户【${uName}】及其所有专属配置吗？此操作无法恢复！`)) return;
          try {
            const res = await apiFetch(`/api/admin/users/${encodeURIComponent(uName)}`, {
              method: 'DELETE',
              headers: {}
            });
            const data = await readJsonResponse(res);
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
          const randomValues = new Uint32Array(12);
          crypto.getRandomValues(randomValues);
          let pwd = '';
          for (const value of randomValues) {
            pwd += chars.charAt(value % chars.length);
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
          const passwordError = passwordValidationError(resetPwdForm.value.password);
          if (passwordError) return showToast(passwordError, 'error');
          if (resetPwdForm.value.password !== resetPwdForm.value.confirmPassword) {
            return showToast('两次输入的密码不一致', 'error');
          }
          submittingResetPwd.value = true;
          try {
            const uName = resetTargetUsername.value;
            const res = await apiFetch(`/api/admin/users/${encodeURIComponent(uName)}/reset-password`, {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
              },
              body: JSON.stringify({ newPassword: resetPwdForm.value.password })
            });
            const data = await readJsonResponse(res);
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
          if (!confirm(`确定要清空重置用户【${uName}】的全部订阅与节点数据吗？此操作不可逆！`)) return;
          try {
            const res = await apiFetch(`/api/admin/users/${encodeURIComponent(uName)}/reset-config`, {
              method: 'POST',
              headers: {
              }
            });
            const data = await readJsonResponse(res);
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
            const res = await apiFetch(`/api/admin/users/${encodeURIComponent(u.username)}/role`, {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
              },
              body: JSON.stringify({ role: u.role })
            });
            const data = await readJsonResponse(res);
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
            const res = await apiFetch(`/api/admin/users/${encodeURIComponent(banTargetUser.value.username)}/status`, {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
              },
              body: JSON.stringify({
                disabled: true,
                durationMinutes,
                disabledUntil,
                reason: banReason.value.trim()
              })
            });
            const data = await readJsonResponse(res);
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
          if (!confirm(`确定要立即解禁并恢复用户【${u.username}】吗？\n\n解禁后：\n1. 该用户可正常登录 Web 管理端\n2. 客户端订阅将立即恢复正常下发`)) {
            return;
          }
          try {
            const res = await apiFetch(`/api/admin/users/${encodeURIComponent(u.username)}/status`, {
              method: 'POST',
              headers: {
                'Content-Type': 'application/json',
              },
              body: JSON.stringify({ disabled: false })
            });
            const data = await readJsonResponse(res);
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

        // 公开运行设置
        const loadSystemSettings = async () => {
          try {
            const res = await apiFetch('/api/system/public-settings');
            if (res.ok) {
              const data = await readJsonResponse(res);
              systemSettings.value = data;
              if (!data.allowRegistration && authMode.value === 'register') {
                switchAuthMode('login');
              }
            }
          } catch {}
        };


        // 切换模式
        const switchMode = async (mode) => {
          if (mode === config.value.mode) return;
          if (mode === 'custom' && !(config.value.customScript || '').trim()) {
            await updateEditorContent();
            config.value.customScript = editorInstance ? editorInstance.getValue() : '';
            if (!config.value.customScript.trim()) {
              return showToast('无法生成当前 GUI 脚本，请稍后重试', 'error');
            }
          }
          config.value.mode = mode;
          markDirty();
          await updateEditorContent();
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
              const res = await apiFetch('/api/preview', {
                method: 'POST',
                headers: {
                  'Content-Type': 'application/json',
                },
                body: JSON.stringify(config.value)
              });
              const d = await readJsonResponse(res);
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
              if (config.value.mode === 'custom' && !updatingEditorProgrammatically) {
                markDirty();
              }
            });
          } else {
            if (editorInstance.getValue() !== code) {
              updatingEditorProgrammatically = true;
              try {
                editorInstance.setValue(code);
              } finally {
                updatingEditorProgrammatically = false;
              }
            }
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

        const fetchVersionInfo = async (silent = false, doCheck = false) => {
          if (!isLoggedIn.value || currentUser.value.isGuest) return;
          if (doCheck) checkingVersion.value = true;
          try {
            const url = doCheck ? '/api/system/version?check=true' : '/api/system/version';
            const res = await apiFetch(url, {
              headers: {}
            });
            if (res.ok) {
              const data = await readJsonResponse(res);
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
            }
          } catch (e) {
            if (doCheck && !silent) showToast('检查更新失败，请稍后重试', 'error');
          } finally {
            checkingVersion.value = false;
          }
        };

        watch(activeTab, (newTab) => {
          if (newTab === 'editor') {
            updateEditorContent();
          } else if (newTab === 'logs') {
            loadLogs();
          } else if (newTab === 'users' || newTab === 'settings') {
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
          await loadSystemSettings();
          // 1. 若本地为免登录访客模式，优先加载本地离线配置
          if (savedIsGuest) {
            await loadConfig();
            return;
          }

          // 2. 使用 HttpOnly Cookie 恢复并校验服务器会话。
          try {
            const res = await apiFetch('/api/session');
            if (res.ok) {
              const data = await readJsonResponse(res);
              if (data.authenticated) {
                currentUser.value = { username: data.username, role: data.role, isGuest: false };
                if (await loadConfig()) {
                  loadSystemSettings();
                  if (data.role === 'admin') {
                    loadAdminUsers();
                    fetchServerBackups();
                  }
                  fetchVersionInfo(true, false);
                } else {
                  await logout();
                }
              }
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
          clashYamlUrl,
          smartSubUrl,
          base64Url,
          singBoxUrl,
          surgeUrl,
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
          promoteForm,
          promoteGuestToCloud,
          login,
          register,
          logout,
          discardUnsavedChanges,
          saveConfig,
          regenerateToken,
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
          setExpirePreset,
          testSubLink,
          testSingleSub,
          availableAutoTestRegions,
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
          copyClashUrl,
          copyBase64Url,
          copySingBoxUrl,
          copySurgeUrl,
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
          systemBackingUp,
          exportSystemSnapshot,
          handleSystemSnapshotImport,
          versionInfo,
          checkingVersion,
          clientCategory,
          clientRulesSubTab,
          clientSubsSubTab,
          showVersionModal,
          openVersionModal,
          fetchVersionInfo,
          expandedVersions,
          toggleVersionDetails,
          getVersionHighlights,
          renderChangelogHtml,
          systemSettings,
          publicOrigin,
          loadSystemSettings,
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
          converterDirectUrlEligible,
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
