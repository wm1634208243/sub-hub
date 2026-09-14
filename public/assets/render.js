window.SubHubRuleSectionRender = (function (Vue) {
const _Vue = Vue
const { createElementVNode: _createElementVNode, createCommentVNode: _createCommentVNode } = _Vue

const _hoisted_1 = { class: "mb-3 last:mb-0" }
const _hoisted_2 = {
  key: 0,
  class: "text-xs font-semibold text-slate-300 mb-1.5 flex items-center justify-between"
}
const _hoisted_3 = { class: "text-[11px] font-mono text-slate-500" }
const _hoisted_4 = { class: "space-y-1.5 mb-2.5" }
const _hoisted_5 = { class: "flex gap-2" }
const _hoisted_6 = ["onUpdate:modelValue", "onKeydown", "placeholder"]
const _hoisted_7 = ["onClick"]
const _hoisted_8 = {
  key: 0,
  class: "relative"
}
const _hoisted_9 = ["onUpdate:modelValue"]
const _hoisted_10 = { class: "flex flex-wrap gap-1.5 max-h-56 overflow-y-auto custom-scrollbar p-1.5 bg-slate-950/40 rounded-xl border border-slate-850" }
const _hoisted_11 = ["onClick"]
const _hoisted_12 = {
  key: 0,
  class: "text-xs text-slate-500 italic py-1 px-1"
}
const _hoisted_13 = {
  key: 1,
  class: "text-xs text-slate-500 italic py-1 px-1"
}

return function render(_ctx, _cache) {
  with (_ctx) {
    const { toDisplayString: _toDisplayString, createElementVNode: _createElementVNode, openBlock: _openBlock, createElementBlock: _createElementBlock, createCommentVNode: _createCommentVNode, vModelText: _vModelText, withModifiers: _withModifiers, withKeys: _withKeys, withDirectives: _withDirectives, renderList: _renderList, Fragment: _Fragment, normalizeClass: _normalizeClass } = _Vue

    return (_openBlock(), _createElementBlock("div", _hoisted_1, [
      title
        ? (_openBlock(), _createElementBlock("div", _hoisted_2, [
            _createElementVNode("span", null, _toDisplayString(title), 1 /* TEXT */),
            _createElementVNode("span", _hoisted_3, _toDisplayString(items ? items.length : 0) + " 个已添加", 1 /* TEXT */)
          ]))
        : _createCommentVNode("v-if", true),
      _createCommentVNode(" 输入框 + 搜索框 "),
      _createElementVNode("div", _hoisted_4, [
        _createElementVNode("div", _hoisted_5, [
          _withDirectives(_createElementVNode("input", {
            "onUpdate:modelValue": $event => ((inputVal) = $event),
            onKeydown: _withKeys(_withModifiers(addItems, ["prevent"]), ["enter"]),
            placeholder: placeholder,
            class: "flex-1 bg-slate-950 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white placeholder-slate-500 focus:outline-none focus:border-cyan-500 transition-colors font-mono"
          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_6), [
            [_vModelText, inputVal]
          ]),
          _createElementVNode("button", {
            onClick: addItems,
            class: "bg-slate-800 hover:bg-slate-700 text-white text-xs px-4 py-2 rounded-xl border border-slate-700 transition-all cursor-pointer font-semibold shrink-0"
          }, " 添加 ", 8 /* PROPS */, _hoisted_7)
        ]),
        _createCommentVNode(" 规则超过5条时提供过滤搜索 "),
        (items && items.length >= 5)
          ? (_openBlock(), _createElementBlock("div", _hoisted_8, [
              _withDirectives(_createElementVNode("input", {
                "onUpdate:modelValue": $event => ((searchQuery) = $event),
                placeholder: "🔍 搜索过滤已添加的项目...",
                class: "w-full bg-slate-950/80 border border-slate-800/80 rounded-lg px-2.5 py-1 text-[11px] text-slate-300 placeholder-slate-600 focus:outline-none focus:border-cyan-500"
              }, null, 8 /* PROPS */, _hoisted_9), [
                [_vModelText, searchQuery]
              ])
            ]))
          : _createCommentVNode("v-if", true)
      ]),
      _createCommentVNode(" 标签网格 (滚动高度合理，不会挤压页面) "),
      _createElementVNode("div", _hoisted_10, [
        (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(filteredItems, (item) => {
          return (_openBlock(), _createElementBlock("span", {
            key: item,
            class: _normalizeClass([badgeColor, "inline-flex items-center gap-1.5 text-xs px-2.5 py-1 rounded-lg border font-mono transition-all group"])
          }, [
            _createElementVNode("span", null, _toDisplayString(item), 1 /* TEXT */),
            _createElementVNode("button", {
              onClick: $event => (removeItem(item)),
              class: "text-slate-400 hover:text-rose-400 transition-colors cursor-pointer text-sm leading-none pl-0.5",
              title: "删除"
            }, " × ", 8 /* PROPS */, _hoisted_11)
          ], 2 /* CLASS */))
        }), 128 /* KEYED_FRAGMENT */)),
        (!items || items.length === 0)
          ? (_openBlock(), _createElementBlock("span", _hoisted_12, "暂无项目，可在上方输入框添加"))
          : (filteredItems.length === 0)
            ? (_openBlock(), _createElementBlock("span", _hoisted_13, "无匹配搜索项"))
            : _createCommentVNode("v-if", true)
      ])
    ]))
  }
}
})(Vue);
window.SubHubRender = (function (Vue) {
const _Vue = Vue
const { createVNode: _createVNode, createElementVNode: _createElementVNode, createCommentVNode: _createCommentVNode, createTextVNode: _createTextVNode, createStaticVNode: _createStaticVNode } = _Vue

const _hoisted_1 = {
  key: 0,
  class: "flex-1 flex items-center justify-center p-4"
}
const _hoisted_2 = { class: "bg-slate-900 border border-slate-800 rounded-3xl p-8 max-w-md w-full shadow-2xl relative overflow-hidden" }
const _hoisted_3 = {
  key: 0,
  class: "flex bg-slate-950 p-1 rounded-xl border border-slate-800 mb-5"
}
const _hoisted_4 = ["onClick"]
const _hoisted_5 = ["onClick"]
const _hoisted_6 = ["onSubmit"]
const _hoisted_7 = ["onUpdate:modelValue"]
const _hoisted_8 = { class: "relative" }
const _hoisted_9 = ["onUpdate:modelValue", "type"]
const _hoisted_10 = ["onClick", "title"]
const _hoisted_11 = {
  key: 0,
  class: "w-4 h-4",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_12 = {
  key: 1,
  class: "w-4 h-4",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_13 = ["disabled"]
const _hoisted_14 = { key: 0 }
const _hoisted_15 = { key: 1 }
const _hoisted_16 = ["onSubmit"]
const _hoisted_17 = ["onUpdate:modelValue"]
const _hoisted_18 = { class: "relative" }
const _hoisted_19 = ["onUpdate:modelValue", "type"]
const _hoisted_20 = ["onClick", "title"]
const _hoisted_21 = {
  key: 0,
  class: "w-4 h-4",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_22 = {
  key: 1,
  class: "w-4 h-4",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_23 = { class: "relative" }
const _hoisted_24 = ["onUpdate:modelValue", "type"]
const _hoisted_25 = ["onClick", "title"]
const _hoisted_26 = {
  key: 0,
  class: "w-4 h-4",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_27 = {
  key: 1,
  class: "w-4 h-4",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_28 = ["disabled"]
const _hoisted_29 = { key: 0 }
const _hoisted_30 = { key: 1 }
const _hoisted_31 = { class: "grid grid-cols-1 sm:grid-cols-2 gap-2.5" }
const _hoisted_32 = ["onClick"]
const _hoisted_33 = ["onClick"]
const _hoisted_34 = { class: "flex items-center justify-center mt-4 pt-3 border-t border-slate-850" }
const _hoisted_35 = ["onClick"]
const _hoisted_36 = { class: "flex-1 flex flex-col" }
const _hoisted_37 = { class: "bg-slate-900/95 backdrop-blur border-b border-slate-800/80 sticky top-0 z-50" }
const _hoisted_38 = { class: "max-w-7xl mx-auto px-2 sm:px-4 lg:px-6 h-14 sm:h-16 flex items-center justify-between gap-2 sm:gap-4" }
const _hoisted_39 = { class: "flex items-center gap-2 sm:gap-2.5 shrink-0 min-w-0" }
const _hoisted_40 = { class: "flex flex-col justify-center" }
const _hoisted_41 = { class: "flex items-center gap-1.5" }
const _hoisted_42 = ["onClick"]
const _hoisted_43 = { class: "hidden sm:flex items-center gap-1 mt-1" }
const _hoisted_44 = ["href"]
const _hoisted_45 = { class: "flex items-center gap-1.5 sm:gap-2.5 shrink-0" }
const _hoisted_46 = { class: "hidden lg:flex items-center bg-slate-950 border border-slate-800 rounded-xl p-1 gap-1 shrink-0" }
const _hoisted_47 = ["onClick"]
const _hoisted_48 = ["onClick"]
const _hoisted_49 = {
  class: "px-2 py-1 text-slate-400 hover:text-white hover:bg-slate-900 rounded-lg text-xs whitespace-nowrap flex items-center gap-1 transition-all cursor-pointer",
  title: "恢复 JSON 配置"
}
const _hoisted_50 = ["onChange"]
const _hoisted_51 = ["onClick"]
const _hoisted_52 = {
  key: 1,
  class: "flex items-center gap-1.5 px-2 py-1 bg-emerald-950/40 border border-emerald-500/40 rounded-xl text-xs whitespace-nowrap shrink-0"
}
const _hoisted_53 = ["onClick"]
const _hoisted_54 = { class: "hidden sm:inline font-semibold text-slate-200 text-xs truncate max-w-[120px]" }
const _hoisted_55 = ["onClick"]
const _hoisted_56 = ["onClick", "disabled", "title", "aria-label"]
const _hoisted_57 = {
  key: 0,
  class: "w-2 h-2 rounded-full bg-amber-400 absolute -top-0.5 -right-0.5 animate-ping"
}
const _hoisted_58 = {
  key: 1,
  class: "w-2 h-2 rounded-full bg-amber-400 absolute -top-0.5 -right-0.5"
}
const _hoisted_59 = { class: "hidden sm:inline" }
const _hoisted_60 = ["onClick", "title"]
const _hoisted_61 = {
  class: "bg-slate-950/90 border-t border-slate-800/80 px-2 sm:px-4 lg:px-6 py-1.5",
  "aria-label": "主导航"
}
const _hoisted_62 = { class: "top-nav-grid max-w-7xl mx-auto" }
const _hoisted_63 = ["onClick"]
const _hoisted_64 = {
  key: 0,
  class: "hidden lg:inline-flex text-[9px] bg-cyan-500/30 text-cyan-200 px-1 rounded-full font-mono"
}
const _hoisted_65 = {
  key: 0,
  class: "text-slate-400"
}
const _hoisted_66 = ["onClick"]
const _hoisted_67 = ["onClick"]
const _hoisted_68 = ["onClick"]
const _hoisted_69 = ["onClick"]
const _hoisted_70 = ["onClick"]
const _hoisted_71 = ["onClick"]
const _hoisted_72 = { class: "max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-6 flex-1 w-full space-y-6" }
const _hoisted_73 = { class: "space-y-6" }
const _hoisted_74 = {
  key: 0,
  class: "bg-gradient-to-r from-slate-900 via-slate-900 to-slate-850 border border-slate-800 rounded-3xl p-5 shadow-xl space-y-3.5"
}
const _hoisted_75 = { class: "flex items-center justify-between gap-3 flex-wrap" }
const _hoisted_76 = { class: "flex items-center gap-2" }
const _hoisted_77 = {
  key: 0,
  class: "bg-rose-500/10 text-rose-400 text-[10px] px-2.5 py-0.5 rounded-full border border-rose-500/20 font-medium"
}
const _hoisted_78 = {
  key: 1,
  class: "bg-amber-500/10 text-amber-300 text-[10px] px-2.5 py-0.5 rounded-full border border-amber-500/20 font-medium"
}
const _hoisted_79 = {
  key: 2,
  class: "bg-emerald-500/10 text-emerald-400 text-[10px] px-2.5 py-0.5 rounded-full border border-emerald-500/20 font-medium"
}
const _hoisted_80 = { class: "bg-gradient-to-r from-cyan-950/40 to-blue-950/40 border border-cyan-500/30 rounded-2xl p-3 flex flex-col sm:flex-row sm:items-center justify-between gap-2.5" }
const _hoisted_81 = { class: "min-w-0 flex-1" }
const _hoisted_82 = { class: "text-xs font-mono text-slate-200 truncate mt-0.5 select-all" }
const _hoisted_83 = ["onClick"]
const _hoisted_84 = { class: "pt-0.5" }
const _hoisted_85 = ["onClick"]
const _hoisted_86 = { class: "text-[11px] font-mono text-cyan-400 flex items-center gap-1" }
const _hoisted_87 = { class: "grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2.5 pt-2.5" }
const _hoisted_88 = { class: "bg-slate-950 p-2.5 rounded-xl border border-slate-800 flex flex-col justify-between gap-1.5" }
const _hoisted_89 = { class: "min-w-0" }
const _hoisted_90 = { class: "text-[11px] font-mono text-slate-400 truncate select-all" }
const _hoisted_91 = ["onClick"]
const _hoisted_92 = { class: "bg-slate-950 p-2.5 rounded-xl border border-slate-800 flex flex-col justify-between gap-1.5" }
const _hoisted_93 = { class: "min-w-0" }
const _hoisted_94 = { class: "text-[11px] font-mono text-slate-400 truncate select-all" }
const _hoisted_95 = ["onClick"]
const _hoisted_96 = { class: "bg-slate-950 p-2.5 rounded-xl border border-slate-800 flex flex-col justify-between gap-1.5" }
const _hoisted_97 = { class: "min-w-0" }
const _hoisted_98 = { class: "text-[11px] font-mono text-slate-400 truncate select-all" }
const _hoisted_99 = ["onClick"]
const _hoisted_100 = { class: "bg-slate-950 p-2.5 rounded-xl border border-slate-800 flex flex-col justify-between gap-1.5" }
const _hoisted_101 = { class: "min-w-0" }
const _hoisted_102 = { class: "text-[11px] font-mono text-slate-400 truncate select-all" }
const _hoisted_103 = ["onClick"]
const _hoisted_104 = { class: "bg-gradient-to-r from-emerald-950/40 via-slate-900 to-slate-900 border border-emerald-500/30 rounded-3xl p-5 shadow-xl space-y-3.5" }
const _hoisted_105 = { class: "flex items-center justify-between gap-3 flex-wrap" }
const _hoisted_106 = { class: "flex items-center gap-2" }
const _hoisted_107 = ["onClick"]
const _hoisted_108 = { class: "grid grid-cols-2 sm:grid-cols-5 gap-2 pt-2 border-t border-slate-800" }
const _hoisted_109 = ["onClick", "disabled"]
const _hoisted_110 = { class: "text-[11px] font-bold text-cyan-400 flex items-center justify-between" }
const _hoisted_111 = {
  key: 0,
  class: "animate-spin text-xs"
}
const _hoisted_112 = ["onClick", "disabled"]
const _hoisted_113 = { class: "text-[11px] font-bold text-amber-400 flex items-center justify-between" }
const _hoisted_114 = {
  key: 0,
  class: "animate-spin text-xs"
}
const _hoisted_115 = ["onClick", "disabled"]
const _hoisted_116 = { class: "text-[11px] font-bold text-rose-400 flex items-center justify-between" }
const _hoisted_117 = {
  key: 0,
  class: "animate-spin text-xs"
}
const _hoisted_118 = ["onClick", "disabled"]
const _hoisted_119 = { class: "text-[11px] font-bold text-emerald-400 flex items-center justify-between" }
const _hoisted_120 = {
  key: 0,
  class: "animate-spin text-xs"
}
const _hoisted_121 = ["onClick", "disabled"]
const _hoisted_122 = { class: "text-[11px] font-bold text-purple-400 flex items-center justify-between" }
const _hoisted_123 = {
  key: 0,
  class: "animate-spin text-xs"
}
const _hoisted_124 = { class: "bg-gradient-to-br from-slate-900 via-slate-900 to-slate-850 border border-slate-800 rounded-3xl p-6 shadow-2xl relative overflow-hidden" }
const _hoisted_125 = { class: "flex flex-col md:flex-row items-start md:items-center justify-between gap-4 mb-5 pb-4 border-b border-slate-800" }
const _hoisted_126 = { class: "flex items-center gap-2 w-full md:w-auto" }
const _hoisted_127 = ["onClick", "disabled"]
const _hoisted_128 = ["onClick"]
const _hoisted_129 = { class: "grid grid-cols-2 lg:grid-cols-4 gap-4 mb-5" }
const _hoisted_130 = { class: "bg-slate-950/80 p-4 rounded-2xl border border-slate-800/90 flex flex-col justify-between" }
const _hoisted_131 = { class: "text-xl font-extrabold text-cyan-400 mt-1 font-mono" }
const _hoisted_132 = { class: "text-[11px] text-slate-500 mt-1" }
const _hoisted_133 = { class: "bg-slate-950/80 p-4 rounded-2xl border border-slate-800/90 flex flex-col justify-between" }
const _hoisted_134 = { class: "text-xl font-extrabold text-emerald-400 mt-1 font-mono" }
const _hoisted_135 = { class: "text-[11px] text-slate-500 mt-1" }
const _hoisted_136 = { class: "bg-slate-950/80 p-4 rounded-2xl border border-slate-800/90 flex flex-col justify-between" }
const _hoisted_137 = { class: "text-[11px] text-slate-500 mt-1" }
const _hoisted_138 = { class: "bg-slate-950/80 p-4 rounded-2xl border border-slate-800/90 flex flex-col justify-between" }
const _hoisted_139 = { class: "text-xl font-extrabold text-white mt-1 font-mono" }
const _hoisted_140 = { class: "text-[11px] text-cyan-400 mt-1" }
const _hoisted_141 = {
  key: 0,
  class: "space-y-1.5"
}
const _hoisted_142 = { class: "flex justify-between text-xs font-medium" }
const _hoisted_143 = { class: "text-cyan-400 font-mono font-bold" }
const _hoisted_144 = { class: "w-full bg-slate-950 h-3 rounded-full overflow-hidden border border-slate-800 p-0.5" }
const _hoisted_145 = { class: "space-y-4" }
const _hoisted_146 = { class: "flex items-center justify-between" }
const _hoisted_147 = { class: "text-sm font-bold text-white flex items-center gap-2" }
const _hoisted_148 = { class: "text-xs text-slate-500 font-normal" }
const _hoisted_149 = {
  key: 0,
  class: "bg-slate-900 border border-dashed border-slate-800 rounded-3xl p-12 text-center space-y-3"
}
const _hoisted_150 = ["onClick"]
const _hoisted_151 = { class: "grid grid-cols-1 md:grid-cols-2 gap-4 items-stretch" }
const _hoisted_152 = { class: "flex items-center justify-between gap-2" }
const _hoisted_153 = { class: "min-w-0 flex-1 flex items-center gap-2" }
const _hoisted_154 = ["title"]
const _hoisted_155 = {
  key: 0,
  class: "text-[10px] bg-slate-800 text-cyan-300 px-2 py-0.5 rounded-md border border-slate-700 font-medium shrink-0"
}
const _hoisted_156 = {
  key: 1,
  class: "text-[10px] bg-purple-500/10 text-purple-300 px-2 py-0.5 rounded-md border border-purple-500/20 font-mono shrink-0"
}
const _hoisted_157 = {
  key: 2,
  class: "text-[10px] bg-amber-500/10 text-amber-400 px-2 py-0.5 rounded-full border border-amber-500/20 font-medium shrink-0"
}
const _hoisted_158 = ["title"]
const _hoisted_159 = {
  key: 4,
  class: "text-[10px] bg-emerald-500/10 text-emerald-400 px-2 py-0.5 rounded-full border border-emerald-500/20 font-mono shrink-0"
}
const _hoisted_160 = { class: "flex items-center gap-2 shrink-0" }
const _hoisted_161 = ["onClick", "title"]
const _hoisted_162 = { class: "text-[11px] font-mono text-slate-500 truncate mt-1.5 select-all" }
const _hoisted_163 = {
  key: 0,
  class: "text-[11px] text-rose-400 font-mono mt-0.5 flex items-center gap-1"
}
const _hoisted_164 = {
  key: 0,
  class: "bg-slate-950 p-3 rounded-xl border border-slate-800/80 space-y-2"
}
const _hoisted_165 = { class: "flex items-center justify-between text-[11px]" }
const _hoisted_166 = { class: "font-mono text-cyan-300 font-bold" }
const _hoisted_167 = { key: 0 }
const _hoisted_168 = {
  key: 0,
  class: "w-full bg-slate-900 h-2 rounded-full overflow-hidden border border-slate-800"
}
const _hoisted_169 = { class: "flex items-center justify-between text-[10px] text-slate-500 pt-0.5" }
const _hoisted_170 = { class: "bg-slate-950/70 p-3 rounded-xl border border-slate-800/80 space-y-1.5" }
const _hoisted_171 = { class: "flex items-center justify-between text-[10px] text-slate-500 pt-1 border-t border-slate-900" }
const _hoisted_172 = { class: "flex items-center justify-between pt-2 border-t border-slate-800/60 text-xs gap-2 flex-wrap" }
const _hoisted_173 = { class: "flex items-center gap-2 text-[10px] text-slate-500 min-w-0" }
const _hoisted_174 = {
  class: "flex items-center gap-1 bg-slate-950 px-2 py-0.5 rounded-md border border-slate-800 text-[10px]",
  title: "指定归属国家：多国家机场选智能识别，单地区VPS可锁定"
}
const _hoisted_175 = ["onUpdate:modelValue", "onChange"]
const _hoisted_176 = {
  class: "truncate",
  title: "收到客户端订阅请求时检查上游缓存是否到期"
}
const _hoisted_177 = { class: "flex items-center gap-2 shrink-0" }
const _hoisted_178 = ["onClick"]
const _hoisted_179 = ["onClick"]
const _hoisted_180 = ["onClick"]
const _hoisted_181 = ["onClick"]
const _hoisted_182 = ["onClick"]
const _hoisted_183 = {
  key: 2,
  class: "pt-3 border-t border-slate-800 space-y-2"
}
const _hoisted_184 = { class: "flex items-center justify-between text-[11px] text-slate-400 flex-wrap gap-2" }
const _hoisted_185 = { class: "flex items-center gap-2" }
const _hoisted_186 = { class: "font-semibold text-slate-300" }
const _hoisted_187 = { class: "text-[10px] bg-amber-500/10 text-amber-300 border border-amber-500/20 px-2 py-0.5 rounded-full font-medium flex items-center gap-1" }
const _hoisted_188 = { class: "flex items-center gap-2 text-[10px]" }
const _hoisted_189 = ["onClick"]
const _hoisted_190 = ["onClick"]
const _hoisted_191 = {
  key: 0,
  class: "text-center py-4 text-xs text-slate-400"
}
const _hoisted_192 = {
  key: 1,
  class: "text-center py-3 text-xs text-slate-500 bg-slate-950 rounded-xl border border-slate-800"
}
const _hoisted_193 = {
  key: 2,
  class: "space-y-1.5 max-h-60 overflow-y-auto custom-scrollbar pr-1"
}
const _hoisted_194 = { class: "min-w-0 flex-1" }
const _hoisted_195 = { class: "font-bold text-white truncate text-[11px]" }
const _hoisted_196 = { class: "text-[10px] text-slate-500 font-mono truncate mt-0.5" }
const _hoisted_197 = { class: "flex items-center gap-1.5 shrink-0" }
const _hoisted_198 = { class: "text-[9px] bg-cyan-500/10 text-cyan-400 border border-cyan-500/20 px-1.5 py-0.5 rounded font-mono font-bold" }
const _hoisted_199 = { class: "text-[10px] bg-slate-900 border border-slate-700 px-2 py-0.5 rounded text-slate-300 font-medium" }
const _hoisted_200 = ["onClick", "title"]
const _hoisted_201 = { class: "bg-slate-900 border border-slate-800 rounded-3xl p-6 shadow-xl space-y-6" }
const _hoisted_202 = { class: "flex items-center justify-between pb-4 border-b border-slate-800" }
const _hoisted_203 = ["onClick"]
const _hoisted_204 = { class: "space-y-4" }
const _hoisted_205 = { class: "grid grid-cols-1 sm:grid-cols-2 gap-3" }
const _hoisted_206 = ["onClick"]
const _hoisted_207 = {
  key: 0,
  class: "text-amber-400 text-sm"
}
const _hoisted_208 = ["onClick"]
const _hoisted_209 = {
  key: 0,
  class: "text-amber-400 text-sm"
}
const _hoisted_210 = {
  key: 0,
  class: "bg-slate-950/80 p-4 rounded-2xl border border-slate-800 space-y-2.5"
}
const _hoisted_211 = { class: "flex items-center justify-between text-xs" }
const _hoisted_212 = { class: "flex items-center gap-2 text-[10px]" }
const _hoisted_213 = ["onClick"]
const _hoisted_214 = ["onClick"]
const _hoisted_215 = { class: "flex flex-wrap gap-2 pt-1" }
const _hoisted_216 = ["onClick"]
const _hoisted_217 = {
  key: 0,
  class: "text-[10px]"
}
const _hoisted_218 = { class: "grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1" }
const _hoisted_219 = ["onUpdate:modelValue", "onInput"]
const _hoisted_220 = ["onUpdate:modelValue", "onInput"]
const _hoisted_221 = { class: "bg-slate-900 border border-slate-800 rounded-3xl p-6 shadow-xl space-y-6" }
const _hoisted_222 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_223 = { class: "bg-slate-950/80 border border-slate-800/80 rounded-2xl p-4 flex items-center justify-between" }
const _hoisted_224 = { class: "relative inline-flex items-center cursor-pointer ml-3 shrink-0" }
const _hoisted_225 = ["onUpdate:modelValue", "onChange"]
const _hoisted_226 = { class: "bg-slate-950/80 border border-slate-800/80 rounded-2xl p-4 flex items-center justify-between" }
const _hoisted_227 = { class: "relative inline-flex items-center cursor-pointer ml-3 shrink-0" }
const _hoisted_228 = ["onUpdate:modelValue", "onChange"]
const _hoisted_229 = { class: "bg-slate-950/80 border border-slate-800/80 rounded-2xl p-4 flex items-center justify-between" }
const _hoisted_230 = { class: "relative inline-flex items-center cursor-pointer ml-3 shrink-0" }
const _hoisted_231 = ["onUpdate:modelValue", "onChange"]
const _hoisted_232 = { class: "bg-slate-950/60 border border-slate-800/80 rounded-2xl p-4 space-y-3" }
const _hoisted_233 = { class: "flex items-center justify-between" }
const _hoisted_234 = ["onClick"]
const _hoisted_235 = {
  key: 0,
  class: "space-y-2"
}
const _hoisted_236 = { class: "text-slate-500 font-mono w-5 shrink-0 text-center" }
const _hoisted_237 = ["onUpdate:modelValue", "onInput"]
const _hoisted_238 = ["onUpdate:modelValue", "onInput"]
const _hoisted_239 = { class: "flex items-center gap-1 text-[11px] text-slate-400 cursor-pointer shrink-0 px-1" }
const _hoisted_240 = ["onUpdate:modelValue", "onChange"]
const _hoisted_241 = ["onClick"]
const _hoisted_242 = {
  key: 1,
  class: "text-xs text-slate-500 italic py-1"
}
const _hoisted_243 = { class: "bg-slate-950/80 border border-slate-800/80 rounded-2xl p-4 space-y-2.5" }
const _hoisted_244 = { class: "grid grid-cols-1 md:grid-cols-3 gap-3" }
const _hoisted_245 = ["onUpdate:modelValue"]
const _hoisted_246 = ["onUpdate:modelValue"]
const _hoisted_247 = { class: "w-full bg-slate-900/90 border border-cyan-500/30 rounded-xl px-3 py-2 text-xs text-emerald-400 font-mono font-semibold truncate flex items-center min-h-[38px]" }
const _hoisted_248 = { class: "bg-slate-900 border border-slate-800 rounded-3xl p-6 shadow-xl space-y-6" }
const _hoisted_249 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_250 = { class: "bg-slate-950/80 border border-slate-800/80 rounded-2xl p-4 flex items-center justify-between" }
const _hoisted_251 = { class: "relative inline-flex items-center cursor-pointer ml-3 shrink-0" }
const _hoisted_252 = ["onUpdate:modelValue", "onChange"]
const _hoisted_253 = { class: "bg-slate-950/80 border border-slate-800/80 rounded-2xl p-4 flex items-center justify-between" }
const _hoisted_254 = { class: "relative inline-flex items-center cursor-pointer ml-3 shrink-0" }
const _hoisted_255 = ["onUpdate:modelValue", "onChange"]
const _hoisted_256 = { class: "bg-slate-950/80 border border-slate-800/80 rounded-2xl p-4 flex items-center justify-between" }
const _hoisted_257 = { class: "w-24 shrink-0" }
const _hoisted_258 = ["onUpdate:modelValue", "onInput"]
const _hoisted_259 = { class: "bg-slate-950/80 border border-slate-800/80 rounded-2xl p-4 space-y-4" }
const _hoisted_260 = { class: "flex items-center justify-between flex-wrap gap-2" }
const _hoisted_261 = { class: "space-y-0.5" }
const _hoisted_262 = { class: "text-xs font-bold text-slate-300 flex items-center gap-2" }
const _hoisted_263 = {
  key: 0,
  class: "inline-flex items-center gap-1 text-[11px] text-amber-400 font-normal"
}
const _hoisted_264 = ["onClick", "disabled"]
const _hoisted_265 = {
  key: 0,
  class: "grid grid-cols-2 sm:grid-cols-4 gap-2 pt-2 border-t border-slate-800/80 text-xs font-mono"
}
const _hoisted_266 = { class: "bg-slate-900/90 border border-slate-800 rounded-xl p-2.5 flex items-center justify-between" }
const _hoisted_267 = { class: "font-bold text-white" }
const _hoisted_268 = { class: "bg-slate-900/90 border border-emerald-500/20 rounded-xl p-2.5 flex items-center justify-between" }
const _hoisted_269 = { class: "font-bold text-emerald-400" }
const _hoisted_270 = { class: "bg-slate-900/90 border border-rose-500/20 rounded-xl p-2.5 flex items-center justify-between" }
const _hoisted_271 = { class: "font-bold text-rose-400" }
const _hoisted_272 = { class: "bg-slate-900/90 border border-cyan-500/20 rounded-xl p-2.5 flex items-center justify-between" }
const _hoisted_273 = { class: "font-bold text-cyan-300" }
const _hoisted_274 = {
  key: 1,
  class: "max-h-72 overflow-y-auto space-y-1.5 pr-1"
}
const _hoisted_275 = { class: "flex items-center gap-2 truncate mr-2" }
const _hoisted_276 = { class: "text-slate-500 font-mono text-[10px] w-5 text-center" }
const _hoisted_277 = { class: "text-slate-200 font-medium truncate" }
const _hoisted_278 = { class: "text-[10px] text-slate-500 font-mono hidden sm:inline" }
const _hoisted_279 = { class: "shrink-0 font-mono text-[11px]" }
const _hoisted_280 = {
  key: 0,
  class: "px-2 py-0.5 rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/20 font-semibold"
}
const _hoisted_281 = {
  key: 1,
  class: "px-2 py-0.5 rounded-md bg-amber-500/10 text-amber-400 border border-amber-500/20 font-semibold"
}
const _hoisted_282 = ["title"]
const _hoisted_283 = {
  key: 2,
  class: "text-xs text-slate-500 italic py-1 text-center"
}
const _hoisted_284 = { class: "space-y-6" }
const _hoisted_285 = { class: "bg-gradient-to-r from-slate-900 via-indigo-950/40 to-slate-900 border border-slate-800 rounded-3xl p-5 sm:p-6 shadow-2xl relative overflow-hidden" }
const _hoisted_286 = { class: "flex flex-col sm:flex-row sm:items-center justify-between gap-4" }
const _hoisted_287 = { class: "flex items-center gap-2 shrink-0" }
const _hoisted_288 = ["onClick"]
const _hoisted_289 = { class: "grid grid-cols-1 lg:grid-cols-12 gap-6" }
const _hoisted_290 = { class: "lg:col-span-7 space-y-5" }
const _hoisted_291 = { class: "bg-slate-900 border border-slate-800 rounded-3xl p-5 sm:p-6 shadow-xl space-y-4" }
const _hoisted_292 = { class: "flex items-center justify-between" }
const _hoisted_293 = { class: "flex items-center gap-2 text-xs" }
const _hoisted_294 = ["onClick"]
const _hoisted_295 = { class: "relative" }
const _hoisted_296 = ["onUpdate:modelValue"]
const _hoisted_297 = { class: "bg-slate-900 border border-slate-800 rounded-3xl p-5 sm:p-6 shadow-xl space-y-4" }
const _hoisted_298 = { class: "grid grid-cols-2 sm:grid-cols-4 gap-2.5" }
const _hoisted_299 = ["onClick"]
const _hoisted_300 = { class: "flex items-center justify-between w-full" }
const _hoisted_301 = { class: "text-base" }
const _hoisted_302 = {
  key: 0,
  class: "w-2 h-2 rounded-full bg-cyan-400 shadow-sm shadow-cyan-400"
}
const _hoisted_303 = { class: "text-xs font-bold text-white" }
const _hoisted_304 = { class: "text-[10px] text-slate-500 line-clamp-1" }
const _hoisted_305 = { class: "bg-slate-900 border border-slate-800 rounded-3xl p-5 sm:p-6 shadow-xl space-y-4" }
const _hoisted_306 = { class: "grid grid-cols-1 sm:grid-cols-2 gap-3" }
const _hoisted_307 = { class: "bg-slate-950 p-3 rounded-2xl border border-slate-800/80 flex items-center justify-between" }
const _hoisted_308 = ["onUpdate:modelValue"]
const _hoisted_309 = { class: "bg-slate-950 p-3 rounded-2xl border border-slate-800/80 flex items-center justify-between" }
const _hoisted_310 = ["onUpdate:modelValue"]
const _hoisted_311 = { class: "bg-slate-950 p-3 rounded-2xl border border-slate-800/80 flex items-center justify-between" }
const _hoisted_312 = ["onUpdate:modelValue"]
const _hoisted_313 = { class: "bg-slate-950 p-3 rounded-2xl border border-slate-800/80 flex items-center justify-between" }
const _hoisted_314 = ["onUpdate:modelValue"]
const _hoisted_315 = { class: "grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1" }
const _hoisted_316 = ["onUpdate:modelValue"]
const _hoisted_317 = ["onUpdate:modelValue"]
const _hoisted_318 = { class: "pt-2" }
const _hoisted_319 = ["onClick", "disabled"]
const _hoisted_320 = {
  key: 0,
  class: "animate-spin text-base"
}
const _hoisted_321 = { class: "lg:col-span-5 space-y-5" }
const _hoisted_322 = { class: "bg-slate-900 border border-slate-800 rounded-3xl p-5 sm:p-6 shadow-xl space-y-4" }
const _hoisted_323 = { class: "flex items-center justify-between" }
const _hoisted_324 = {
  key: 0,
  class: "text-[10px] bg-emerald-500/10 text-emerald-400 px-2 py-0.5 rounded-full border border-emerald-500/20 font-mono"
}
const _hoisted_325 = { class: "relative flex items-center" }
const _hoisted_326 = ["value", "placeholder"]
const _hoisted_327 = ["onClick", "disabled"]
const _hoisted_328 = { class: "space-y-2 pt-1" }
const _hoisted_329 = { class: "grid grid-cols-2 gap-2" }
const _hoisted_330 = ["onClick", "disabled"]
const _hoisted_331 = ["onClick", "disabled"]
const _hoisted_332 = ["onClick", "disabled"]
const _hoisted_333 = ["onClick", "disabled"]
const _hoisted_334 = {
  key: 0,
  class: "bg-slate-950 p-3 rounded-2xl border border-slate-800/80 space-y-1.5"
}
const _hoisted_335 = { class: "text-[11px] text-slate-400 flex items-center justify-between" }
const _hoisted_336 = { class: "text-cyan-300 font-mono font-bold" }
const _hoisted_337 = {
  key: 0,
  class: "text-[10px] text-amber-400 font-mono"
}
const _hoisted_338 = {
  key: 1,
  class: "flex items-center gap-1.5 flex-wrap"
}
const _hoisted_339 = { class: "text-cyan-400 font-mono" }
const _hoisted_340 = { class: "bg-slate-900 border border-slate-800 rounded-3xl p-5 sm:p-6 shadow-xl space-y-3.5 flex flex-col" }
const _hoisted_341 = { class: "flex items-center justify-between" }
const _hoisted_342 = { class: "flex items-center gap-2" }
const _hoisted_343 = ["onClick", "disabled"]
const _hoisted_344 = ["onClick", "disabled"]
const _hoisted_345 = { class: "bg-slate-950 border border-slate-800 rounded-2xl p-3 max-h-80 overflow-y-auto custom-scrollbar font-mono text-[11px] text-slate-300 leading-relaxed whitespace-pre select-all" }
const _hoisted_346 = { class: "space-y-5" }
const _hoisted_347 = {
  key: 0,
  class: "bg-gradient-to-r from-slate-900 via-slate-900 to-indigo-950/40 border border-slate-800 rounded-3xl p-5 shadow-xl space-y-3"
}
const _hoisted_348 = { class: "bg-slate-950/80 border border-slate-800 rounded-2xl p-2.5 sm:p-3 flex flex-col sm:flex-row sm:items-center justify-between gap-2.5" }
const _hoisted_349 = { class: "min-w-0 flex-1 font-mono text-xs text-purple-300 truncate select-all" }
const _hoisted_350 = { class: "flex items-center gap-2 shrink-0" }
const _hoisted_351 = ["onClick"]
const _hoisted_352 = ["onClick"]
const _hoisted_353 = { class: "bg-gradient-to-r from-purple-950/40 via-slate-900 to-slate-900 border border-purple-500/30 rounded-3xl p-5 shadow-xl space-y-3" }
const _hoisted_354 = { class: "flex flex-col sm:flex-row sm:items-center justify-between gap-3" }
const _hoisted_355 = { class: "flex items-center gap-2 shrink-0" }
const _hoisted_356 = ["onClick", "disabled"]
const _hoisted_357 = ["onClick"]
const _hoisted_358 = { class: "grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4" }
const _hoisted_359 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-4" }
const _hoisted_360 = ["onUpdate:modelValue", "onChange"]
const _hoisted_361 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-4 flex items-center justify-between" }
const _hoisted_362 = ["onUpdate:modelValue", "onChange"]
const _hoisted_363 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-4 flex items-center justify-between" }
const _hoisted_364 = ["onUpdate:modelValue", "onChange"]
const _hoisted_365 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-4 flex items-center justify-between" }
const _hoisted_366 = ["onUpdate:modelValue", "onChange"]
const _hoisted_367 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-5 space-y-4 shadow-xl" }
const _hoisted_368 = { class: "flex flex-col sm:flex-row sm:items-center justify-between gap-3 pb-4 border-b border-slate-800/80" }
const _hoisted_369 = { class: "flex items-center gap-2 bg-slate-950 px-3 py-1.5 rounded-xl border border-slate-800 shrink-0" }
const _hoisted_370 = ["onUpdate:modelValue", "onChange"]
const _hoisted_371 = { class: "grid grid-cols-2 sm:grid-cols-4 gap-3" }
const _hoisted_372 = { class: "flex items-center gap-2.5 bg-slate-950 p-3 rounded-xl border border-slate-800 cursor-pointer hover:border-slate-700 transition-colors" }
const _hoisted_373 = ["onUpdate:modelValue", "onChange"]
const _hoisted_374 = { class: "flex items-center gap-2.5 bg-slate-950 p-3 rounded-xl border border-slate-800 cursor-pointer hover:border-slate-700 transition-colors" }
const _hoisted_375 = ["onUpdate:modelValue", "onChange"]
const _hoisted_376 = { class: "flex items-center gap-2.5 bg-slate-950 p-3 rounded-xl border border-slate-800 cursor-pointer hover:border-slate-700 transition-colors" }
const _hoisted_377 = ["onUpdate:modelValue", "onChange"]
const _hoisted_378 = { class: "flex items-center gap-2.5 bg-slate-950 p-3 rounded-xl border border-slate-800 cursor-pointer hover:border-slate-700 transition-colors" }
const _hoisted_379 = ["onUpdate:modelValue", "onChange"]
const _hoisted_380 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-5 space-y-4 shadow-xl" }
const _hoisted_381 = { class: "grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3" }
const _hoisted_382 = { class: "bg-slate-950 p-3 rounded-xl border border-slate-800 flex items-center justify-between" }
const _hoisted_383 = ["onUpdate:modelValue", "onChange"]
const _hoisted_384 = { class: "bg-slate-950 p-3 rounded-xl border border-slate-800 flex items-center justify-between" }
const _hoisted_385 = ["onUpdate:modelValue", "onChange"]
const _hoisted_386 = { class: "bg-slate-950 p-3 rounded-xl border border-slate-800 flex items-center justify-between" }
const _hoisted_387 = ["onUpdate:modelValue", "onChange"]
const _hoisted_388 = { class: "bg-slate-950 p-3 rounded-xl border border-slate-800 flex items-center justify-between" }
const _hoisted_389 = ["onUpdate:modelValue", "onChange"]
const _hoisted_390 = { class: "bg-slate-950 p-3 rounded-xl border border-slate-800 flex items-center justify-between" }
const _hoisted_391 = ["onUpdate:modelValue", "onChange"]
const _hoisted_392 = { class: "bg-slate-950 p-3 rounded-xl border border-slate-800 flex items-center justify-between" }
const _hoisted_393 = ["onUpdate:modelValue", "onChange"]
const _hoisted_394 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-5 shadow-xl" }
const _hoisted_395 = ["onClick"]
const _hoisted_396 = { class: "text-xs text-slate-400 hover:text-white flex items-center gap-1 shrink-0" }
const _hoisted_397 = { class: "mt-4 pt-4 border-t border-slate-800/80 space-y-4" }
const _hoisted_398 = { class: "grid grid-cols-1 md:grid-cols-2 gap-4" }
const _hoisted_399 = { class: "bg-slate-950 p-3.5 rounded-xl border border-slate-800" }
const _hoisted_400 = ["onUpdate:modelValue", "onInput"]
const _hoisted_401 = { class: "bg-slate-950 p-3.5 rounded-xl border border-slate-800 flex items-center justify-between" }
const _hoisted_402 = ["onUpdate:modelValue", "onChange"]
const _hoisted_403 = { class: "grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3" }
const _hoisted_404 = { class: "bg-slate-950 p-3 rounded-xl border border-slate-800 flex items-center justify-between" }
const _hoisted_405 = ["onUpdate:modelValue", "onChange"]
const _hoisted_406 = { class: "bg-slate-950 p-3 rounded-xl border border-slate-800 flex items-center justify-between" }
const _hoisted_407 = ["onUpdate:modelValue", "onChange"]
const _hoisted_408 = { class: "bg-slate-950 p-3 rounded-xl border border-slate-800 flex items-center justify-between" }
const _hoisted_409 = ["onUpdate:modelValue", "onChange"]
const _hoisted_410 = { class: "bg-slate-950 p-3 rounded-xl border border-slate-800 flex items-center justify-between" }
const _hoisted_411 = ["onUpdate:modelValue", "onChange"]
const _hoisted_412 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-5 shadow-xl" }
const _hoisted_413 = ["onClick"]
const _hoisted_414 = { class: "text-xs text-slate-400 hover:text-white flex items-center gap-1 shrink-0" }
const _hoisted_415 = { class: "mt-4 pt-4 border-t border-slate-800/80 grid grid-cols-1 md:grid-cols-2 gap-4" }
const _hoisted_416 = { class: "grid grid-cols-1 lg:grid-cols-2 gap-6" }
const _hoisted_417 = { class: "bg-slate-900 border border-rose-500/25 rounded-2xl p-5 shadow-xl flex flex-col" }
const _hoisted_418 = { class: "flex items-center justify-between mb-3.5 pb-3 border-b border-slate-800" }
const _hoisted_419 = { class: "text-xs bg-rose-500/10 text-rose-400 px-2.5 py-0.5 rounded-full font-mono border border-rose-500/20" }
const _hoisted_420 = { class: "grid grid-cols-4 gap-1 bg-slate-950 p-1 rounded-xl border border-slate-800 mb-4 text-xs font-medium" }
const _hoisted_421 = ["onClick"]
const _hoisted_422 = { class: "text-[10px] font-mono opacity-80" }
const _hoisted_423 = ["onClick"]
const _hoisted_424 = { class: "text-[10px] font-mono opacity-80" }
const _hoisted_425 = ["onClick"]
const _hoisted_426 = { class: "text-[10px] font-mono opacity-80" }
const _hoisted_427 = ["onClick"]
const _hoisted_428 = { class: "text-[10px] font-mono opacity-80" }
const _hoisted_429 = { class: "bg-slate-900 border border-emerald-500/25 rounded-2xl p-5 shadow-xl flex flex-col" }
const _hoisted_430 = { class: "flex items-center justify-between mb-3.5 pb-3 border-b border-slate-800" }
const _hoisted_431 = { class: "text-xs bg-emerald-500/10 text-emerald-400 px-2.5 py-0.5 rounded-full font-mono border border-emerald-500/20" }
const _hoisted_432 = { class: "grid grid-cols-4 gap-1 bg-slate-950 p-1 rounded-xl border border-slate-800 mb-4 text-xs font-medium" }
const _hoisted_433 = ["onClick"]
const _hoisted_434 = { class: "text-[10px] font-mono opacity-80" }
const _hoisted_435 = ["onClick"]
const _hoisted_436 = { class: "text-[10px] font-mono opacity-80" }
const _hoisted_437 = ["onClick"]
const _hoisted_438 = { class: "text-[10px] font-mono opacity-80" }
const _hoisted_439 = ["onClick"]
const _hoisted_440 = { class: "text-[10px] font-mono opacity-80" }
const _hoisted_441 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-5 shadow-xl" }
const _hoisted_442 = { class: "flex items-center justify-between mb-4 pb-3 border-b border-slate-800" }
const _hoisted_443 = { class: "text-xs bg-slate-800 text-slate-300 px-2.5 py-0.5 rounded-full font-mono" }
const _hoisted_444 = { class: "space-y-4" }
const _hoisted_445 = { class: "flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3 bg-slate-900 border border-slate-800 rounded-2xl p-4.5" }
const _hoisted_446 = { class: "text-xs text-slate-400 mt-1" }
const _hoisted_447 = { class: "flex items-center bg-slate-950 p-1 rounded-xl border border-slate-800" }
const _hoisted_448 = ["onClick"]
const _hoisted_449 = ["onClick"]
const _hoisted_450 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-4.5 shadow-xl" }
const _hoisted_451 = { class: "flex items-center justify-between mb-3 flex-wrap gap-2" }
const _hoisted_452 = { class: "flex items-center gap-2" }
const _hoisted_453 = ["onClick"]
const _hoisted_454 = ["onClick"]
const _hoisted_455 = ["onClick"]
const _hoisted_456 = ["onClick"]
const _hoisted_457 = { class: "space-y-6" }
const _hoisted_458 = {
  key: 0,
  class: "bg-gradient-to-r from-slate-900 via-slate-900 to-slate-850 border border-slate-800 rounded-3xl p-5 shadow-xl"
}
const _hoisted_459 = { class: "flex flex-col lg:flex-row lg:items-center justify-between gap-4" }
const _hoisted_460 = { class: "space-y-1" }
const _hoisted_461 = { class: "flex items-center gap-2 flex-wrap" }
const _hoisted_462 = {
  key: 0,
  class: "bg-rose-500/20 text-rose-300 text-[10px] px-2 py-0.5 rounded-full border border-rose-500/30 font-medium"
}
const _hoisted_463 = {
  key: 1,
  class: "bg-amber-500/20 text-amber-300 text-[10px] px-2 py-0.5 rounded-full border border-amber-500/30 font-medium"
}
const _hoisted_464 = {
  key: 2,
  class: "bg-emerald-500/20 text-emerald-300 text-[10px] px-2 py-0.5 rounded-full border border-emerald-500/30 font-medium"
}
const _hoisted_465 = { class: "text-xs text-slate-400 font-mono flex items-center gap-2 flex-wrap" }
const _hoisted_466 = { class: "text-cyan-300 font-bold bg-slate-950 px-2.5 py-0.5 rounded border border-slate-800 select-all" }
const _hoisted_467 = { class: "flex items-center gap-2 flex-wrap" }
const _hoisted_468 = { class: "relative flex items-center" }
const _hoisted_469 = ["onUpdate:modelValue"]
const _hoisted_470 = ["onClick"]
const _hoisted_471 = ["onClick"]
const _hoisted_472 = ["onClick"]
const _hoisted_473 = { class: "bg-gradient-to-r from-emerald-950/50 via-slate-900 to-slate-850 border border-emerald-500/30 rounded-3xl p-5 shadow-xl" }
const _hoisted_474 = { class: "flex flex-col lg:flex-row lg:items-center justify-between gap-4" }
const _hoisted_475 = { class: "flex items-center gap-2 shrink-0" }
const _hoisted_476 = ["onClick"]
const _hoisted_477 = { class: "bg-slate-900 border border-slate-800 rounded-3xl p-6 shadow-xl space-y-6" }
const _hoisted_478 = {
  key: 0,
  class: "grid grid-cols-1 md:grid-cols-3 gap-3"
}
const _hoisted_479 = ["onClick"]
const _hoisted_480 = { class: "space-y-1" }
const _hoisted_481 = { class: "flex items-center gap-2" }
const _hoisted_482 = {
  key: 0,
  class: "text-[10px] bg-purple-500 text-white px-1.5 py-0.2 rounded-full font-semibold"
}
const _hoisted_483 = ["onClick"]
const _hoisted_484 = { class: "space-y-1" }
const _hoisted_485 = { class: "flex items-center gap-2" }
const _hoisted_486 = {
  key: 0,
  class: "text-[10px] bg-cyan-500 text-slate-950 px-1.5 py-0.2 rounded-full font-bold"
}
const _hoisted_487 = ["onClick"]
const _hoisted_488 = { class: "space-y-1" }
const _hoisted_489 = { class: "flex items-center gap-2" }
const _hoisted_490 = {
  key: 0,
  class: "text-[10px] bg-slate-700 text-white px-1.5 py-0.2 rounded-full font-medium"
}
const _hoisted_491 = { class: "grid grid-cols-1 md:grid-cols-3 gap-3" }
const _hoisted_492 = ["onClick"]
const _hoisted_493 = { class: "space-y-1" }
const _hoisted_494 = { class: "flex items-center gap-2" }
const _hoisted_495 = {
  key: 0,
  class: "text-[10px] bg-emerald-500 text-slate-950 px-1.5 py-0.2 rounded-full font-bold"
}
const _hoisted_496 = ["onClick"]
const _hoisted_497 = { class: "space-y-1" }
const _hoisted_498 = { class: "flex items-center gap-2" }
const _hoisted_499 = {
  key: 0,
  class: "text-[10px] bg-cyan-500 text-slate-950 px-1.5 py-0.2 rounded-full font-bold"
}
const _hoisted_500 = ["onClick"]
const _hoisted_501 = { class: "space-y-1" }
const _hoisted_502 = { class: "flex items-center gap-2" }
const _hoisted_503 = {
  key: 0,
  class: "text-[10px] bg-slate-700 text-white px-1.5 py-0.2 rounded-full font-medium"
}
const _hoisted_504 = {
  key: 2,
  class: "space-y-5"
}
const _hoisted_505 = { class: "bg-gradient-to-r from-purple-950/40 via-slate-950 to-slate-950 border border-purple-500/30 rounded-2xl p-4.5 space-y-3" }
const _hoisted_506 = { class: "flex flex-col sm:flex-row sm:items-center justify-between gap-3" }
const _hoisted_507 = ["onClick"]
const _hoisted_508 = { class: "bg-slate-950 p-2.5 rounded-xl border border-purple-900/40 flex items-center justify-between gap-2 text-xs font-mono" }
const _hoisted_509 = { class: "text-purple-300 truncate select-all" }
const _hoisted_510 = { class: "flex items-center gap-2 border-b border-slate-800 pb-2 text-xs" }
const _hoisted_511 = ["onClick"]
const _hoisted_512 = ["onClick"]
const _hoisted_513 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_514 = { class: "bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5" }
const _hoisted_515 = ["onClick"]
const _hoisted_516 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_517 = {
  key: 3,
  class: "space-y-5"
}
const _hoisted_518 = { class: "bg-gradient-to-r from-cyan-950/40 via-slate-950 to-slate-950 border border-cyan-500/30 rounded-2xl p-4.5 space-y-3" }
const _hoisted_519 = { class: "flex flex-col sm:flex-row sm:items-center justify-between gap-3" }
const _hoisted_520 = ["onClick"]
const _hoisted_521 = { class: "grid grid-cols-2 sm:grid-cols-4 gap-2 pt-2 border-t border-slate-800" }
const _hoisted_522 = ["onClick"]
const _hoisted_523 = ["onClick"]
const _hoisted_524 = ["onClick"]
const _hoisted_525 = ["onClick"]
const _hoisted_526 = { class: "flex items-center gap-2 border-b border-slate-800 pb-2 text-xs overflow-x-auto custom-scrollbar" }
const _hoisted_527 = ["onClick"]
const _hoisted_528 = ["onClick"]
const _hoisted_529 = ["onClick"]
const _hoisted_530 = ["onClick"]
const _hoisted_531 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_532 = { class: "bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5" }
const _hoisted_533 = ["onClick"]
const _hoisted_534 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_535 = { class: "bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5" }
const _hoisted_536 = ["onClick"]
const _hoisted_537 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_538 = { class: "bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5" }
const _hoisted_539 = ["onClick"]
const _hoisted_540 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_541 = { class: "bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5" }
const _hoisted_542 = ["onClick"]
const _hoisted_543 = {
  key: 4,
  class: "space-y-6"
}
const _hoisted_544 = { class: "bg-gradient-to-r from-emerald-950/60 to-slate-900 border border-emerald-500/30 rounded-2xl p-5 shadow-xl space-y-3.5" }
const _hoisted_545 = { class: "flex flex-col sm:flex-row sm:items-center justify-between gap-3" }
const _hoisted_546 = ["onClick"]
const _hoisted_547 = { class: "grid grid-cols-2 sm:grid-cols-5 gap-2.5 pt-2 border-t border-slate-800" }
const _hoisted_548 = ["onClick", "disabled"]
const _hoisted_549 = { class: "text-[11px] font-bold text-cyan-400 flex items-center justify-between" }
const _hoisted_550 = {
  key: 0,
  class: "animate-spin text-xs"
}
const _hoisted_551 = ["onClick", "disabled"]
const _hoisted_552 = { class: "text-[11px] font-bold text-amber-400 flex items-center justify-between" }
const _hoisted_553 = {
  key: 0,
  class: "animate-spin text-xs"
}
const _hoisted_554 = ["onClick", "disabled"]
const _hoisted_555 = { class: "text-[11px] font-bold text-rose-400 flex items-center justify-between" }
const _hoisted_556 = {
  key: 0,
  class: "animate-spin text-xs"
}
const _hoisted_557 = ["onClick", "disabled"]
const _hoisted_558 = { class: "text-[11px] font-bold text-emerald-400 flex items-center justify-between" }
const _hoisted_559 = {
  key: 0,
  class: "animate-spin text-xs"
}
const _hoisted_560 = ["onClick", "disabled"]
const _hoisted_561 = { class: "text-[11px] font-bold text-purple-400 flex items-center justify-between" }
const _hoisted_562 = {
  key: 0,
  class: "animate-spin text-xs"
}
const _hoisted_563 = { class: "space-y-4 pt-2" }
const _hoisted_564 = { class: "flex items-center gap-2 border-b border-slate-800 pb-2 text-xs overflow-x-auto custom-scrollbar" }
const _hoisted_565 = ["onClick"]
const _hoisted_566 = ["onClick"]
const _hoisted_567 = ["onClick"]
const _hoisted_568 = ["onClick"]
const _hoisted_569 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_570 = { class: "bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5" }
const _hoisted_571 = ["onClick", "disabled"]
const _hoisted_572 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_573 = { class: "bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5" }
const _hoisted_574 = ["onClick", "disabled"]
const _hoisted_575 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_576 = { class: "bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5" }
const _hoisted_577 = ["onClick", "disabled"]
const _hoisted_578 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4" }
const _hoisted_579 = { class: "bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5" }
const _hoisted_580 = ["onClick", "disabled"]
const _hoisted_581 = { class: "grid grid-cols-1 md:grid-cols-2 gap-4 text-xs" }
const _hoisted_582 = { class: "space-y-4" }
const _hoisted_583 = { class: "bg-slate-900 border border-slate-800 rounded-2xl sm:rounded-3xl p-4 sm:p-6 shadow-xl" }
const _hoisted_584 = { class: "flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3 mb-4 pb-4 border-b border-slate-800" }
const _hoisted_585 = { class: "space-y-0.5" }
const _hoisted_586 = { class: "text-sm sm:text-base font-bold text-white flex items-center gap-2 flex-wrap" }
const _hoisted_587 = { class: "text-[10px] bg-cyan-500/10 text-cyan-300 border border-cyan-500/20 px-2 py-0.5 rounded-full font-mono font-normal" }
const _hoisted_588 = { class: "flex items-center gap-2 w-full sm:w-auto justify-end" }
const _hoisted_589 = ["onClick"]
const _hoisted_590 = ["onClick"]
const _hoisted_591 = {
  key: 0,
  class: "py-16 text-center space-y-3"
}
const _hoisted_592 = { class: "space-y-3 block md:hidden" }
const _hoisted_593 = { class: "flex items-center justify-between gap-2 flex-wrap" }
const _hoisted_594 = { class: "flex items-center gap-1.5 flex-wrap" }
const _hoisted_595 = {
  key: 0,
  class: "bg-purple-500/15 text-purple-300 border border-purple-500/30 px-2 py-0.5 rounded-md font-medium text-[11px]"
}
const _hoisted_596 = {
  key: 1,
  class: "bg-cyan-500/15 text-cyan-300 border border-cyan-500/30 px-2 py-0.5 rounded-md font-medium text-[11px]"
}
const _hoisted_597 = {
  key: 2,
  class: "bg-blue-500/15 text-blue-300 border border-blue-500/30 px-2 py-0.5 rounded-md font-medium text-[11px]"
}
const _hoisted_598 = {
  key: 3,
  class: "bg-emerald-500/15 text-emerald-300 border border-emerald-500/30 px-2 py-0.5 rounded-md font-medium text-[11px]"
}
const _hoisted_599 = {
  key: 4,
  class: "bg-amber-500/15 text-amber-300 border border-amber-500/30 px-2 py-0.5 rounded-md font-medium text-[11px]"
}
const _hoisted_600 = {
  key: 5,
  class: "bg-rose-500/15 text-rose-300 border border-rose-500/30 px-2 py-0.5 rounded-md font-medium text-[11px]"
}
const _hoisted_601 = {
  key: 6,
  class: "bg-teal-500/15 text-teal-300 border border-teal-500/30 px-2 py-0.5 rounded-md font-medium text-[11px]"
}
const _hoisted_602 = {
  key: 7,
  class: "bg-indigo-500/15 text-indigo-300 border border-indigo-500/30 px-2 py-0.5 rounded-md font-medium text-[11px]"
}
const _hoisted_603 = {
  key: 8,
  class: "bg-slate-800 text-slate-300 border border-slate-700 px-2 py-0.5 rounded-md font-medium text-[11px]"
}
const _hoisted_604 = {
  key: 9,
  class: "bg-emerald-500/10 text-emerald-400 border border-emerald-500/20 px-1.5 py-0.2 rounded text-[10px] font-semibold font-mono"
}
const _hoisted_605 = {
  key: 10,
  class: "bg-rose-500/10 text-rose-400 border border-rose-500/20 px-1.5 py-0.2 rounded text-[10px] font-semibold font-mono"
}
const _hoisted_606 = {
  key: 11,
  class: "bg-amber-500/10 text-amber-400 border border-amber-500/20 px-1.5 py-0.2 rounded text-[10px] font-semibold font-mono"
}
const _hoisted_607 = { class: "text-cyan-400 font-mono text-[10px] shrink-0" }
const _hoisted_608 = { class: "flex items-center gap-1.5 text-xs" }
const _hoisted_609 = { class: "font-mono font-semibold text-emerald-400 text-xs" }
const _hoisted_610 = {
  key: 0,
  class: "text-slate-200 text-xs font-medium leading-relaxed bg-slate-900/80 p-2.5 rounded-xl border border-slate-800/80"
}
const _hoisted_611 = {
  key: 1,
  class: "text-[10px] text-slate-400 font-mono break-all bg-black/40 p-2 rounded-xl border border-slate-800/50 leading-relaxed"
}
const _hoisted_612 = { class: "hidden md:block overflow-x-auto" }
const _hoisted_613 = { class: "w-full text-left text-xs font-sans" }
const _hoisted_614 = { class: "divide-y divide-slate-800/60 font-mono" }
const _hoisted_615 = { class: "py-3 px-3 text-cyan-300 whitespace-nowrap text-[11px]" }
const _hoisted_616 = { class: "py-3 px-3 whitespace-nowrap font-sans text-xs" }
const _hoisted_617 = {
  key: 0,
  class: "bg-purple-500/15 text-purple-300 border border-purple-500/30 px-2 py-0.5 rounded-md font-medium"
}
const _hoisted_618 = {
  key: 1,
  class: "bg-cyan-500/15 text-cyan-300 border border-cyan-500/30 px-2 py-0.5 rounded-md font-medium"
}
const _hoisted_619 = {
  key: 2,
  class: "bg-blue-500/15 text-blue-300 border border-blue-500/30 px-2 py-0.5 rounded-md font-medium"
}
const _hoisted_620 = {
  key: 3,
  class: "bg-emerald-500/15 text-emerald-300 border border-emerald-500/30 px-2 py-0.5 rounded-md font-medium"
}
const _hoisted_621 = {
  key: 4,
  class: "bg-amber-500/15 text-amber-300 border border-amber-500/30 px-2 py-0.5 rounded-md font-medium"
}
const _hoisted_622 = {
  key: 5,
  class: "bg-rose-500/15 text-rose-300 border border-rose-500/30 px-2 py-0.5 rounded-md font-medium"
}
const _hoisted_623 = {
  key: 6,
  class: "bg-teal-500/15 text-teal-300 border border-teal-500/30 px-2 py-0.5 rounded-md font-medium"
}
const _hoisted_624 = {
  key: 7,
  class: "bg-indigo-500/15 text-indigo-300 border border-indigo-500/30 px-2 py-0.5 rounded-md font-medium"
}
const _hoisted_625 = {
  key: 8,
  class: "bg-slate-800 text-slate-300 border border-slate-700 px-2 py-0.5 rounded-md font-medium"
}
const _hoisted_626 = { class: "py-3 px-3 whitespace-nowrap" }
const _hoisted_627 = {
  key: 0,
  class: "bg-emerald-500/10 text-emerald-400 border border-emerald-500/20 px-2 py-0.5 rounded text-[11px] font-semibold"
}
const _hoisted_628 = {
  key: 1,
  class: "bg-rose-500/10 text-rose-400 border border-rose-500/20 px-2 py-0.5 rounded text-[11px] font-semibold"
}
const _hoisted_629 = {
  key: 2,
  class: "bg-amber-500/10 text-amber-400 border border-amber-500/20 px-2 py-0.5 rounded text-[11px] font-semibold"
}
const _hoisted_630 = { class: "py-3 px-3 text-emerald-400 font-semibold whitespace-nowrap text-xs" }
const _hoisted_631 = { class: "py-3 px-3 max-w-md break-all font-sans" }
const _hoisted_632 = {
  key: 0,
  class: "text-slate-200 font-medium text-xs mb-0.5"
}
const _hoisted_633 = { class: "text-[11px] text-slate-400 font-mono break-all" }
const _hoisted_634 = { class: "space-y-6" }
const _hoisted_635 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-6 shadow-xl space-y-5" }
const _hoisted_636 = { class: "flex flex-col sm:flex-row sm:items-center justify-between gap-4 pb-4 border-b border-slate-800" }
const _hoisted_637 = {
  key: 0,
  class: "inline-flex items-center gap-1.5 px-3 py-1 bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 text-xs font-semibold rounded-full"
}
const _hoisted_638 = {
  key: 1,
  class: "inline-flex items-center gap-1.5 px-3 py-1 bg-cyan-500/10 border border-cyan-500/30 text-cyan-400 text-xs font-semibold rounded-full"
}
const _hoisted_639 = { class: "grid grid-cols-1 md:grid-cols-2 gap-4" }
const _hoisted_640 = { class: "flex items-center justify-between" }
const _hoisted_641 = {
  key: 0,
  class: "text-[10px] bg-cyan-500 text-slate-950 font-bold px-2 py-0.5 rounded-full"
}
const _hoisted_642 = { class: "flex items-center justify-between" }
const _hoisted_643 = {
  key: 0,
  class: "text-[10px] bg-emerald-500 text-slate-950 font-bold px-2 py-0.5 rounded-full"
}
const _hoisted_644 = {
  key: 0,
  class: "p-4 rounded-xl bg-cyan-950/20 border border-cyan-500/30 flex flex-col sm:flex-row sm:items-center justify-between gap-3 text-xs"
}
const _hoisted_645 = ["onClick"]
const _hoisted_646 = {
  key: 0,
  class: "bg-slate-900 border border-rose-500/30 p-5 shadow-xl space-y-4"
}
const _hoisted_647 = { class: "flex flex-col sm:flex-row sm:items-center justify-between gap-4" }
const _hoisted_648 = { class: "space-y-1" }
const _hoisted_649 = { class: "text-xs text-slate-400 leading-relaxed" }
const _hoisted_650 = { class: "font-mono text-slate-200" }
const _hoisted_651 = ["onClick", "disabled"]
const _hoisted_652 = {
  key: 1,
  class: "space-y-6"
}
const _hoisted_653 = { class: "grid grid-cols-1 lg:grid-cols-3 gap-6" }
const _hoisted_654 = { class: "lg:col-span-2 bg-slate-900 border border-slate-800 rounded-2xl p-5 shadow-xl" }
const _hoisted_655 = { class: "flex items-center justify-between mb-4 pb-3 border-b border-slate-800" }
const _hoisted_656 = ["onClick", "disabled"]
const _hoisted_657 = {
  key: 0,
  class: "animate-spin w-3.5 h-3.5",
  fill: "none",
  viewBox: "0 0 24 24"
}
const _hoisted_658 = { class: "hidden md:block overflow-x-auto" }
const _hoisted_659 = { class: "w-full text-left text-xs" }
const _hoisted_660 = { class: "divide-y divide-slate-800/60 font-mono" }
const _hoisted_661 = { key: 0 }
const _hoisted_662 = {
  colspan: "5",
  class: "py-8 text-center text-slate-500 font-sans"
}
const _hoisted_663 = {
  key: 0,
  class: "inline-flex items-center gap-2 text-cyan-400"
}
const _hoisted_664 = {
  key: 1,
  class: "space-y-1"
}
const _hoisted_665 = ["onClick"]
const _hoisted_666 = { class: "py-3 px-3 font-semibold text-white flex items-center gap-1.5" }
const _hoisted_667 = {
  key: 0,
  class: "text-[10px] text-cyan-400 bg-cyan-500/10 px-1.5 py-0.2 rounded border border-cyan-500/20"
}
const _hoisted_668 = {
  key: 1,
  class: "text-[10px] text-rose-400 bg-rose-500/10 px-1.5 py-0.2 rounded border border-rose-500/20"
}
const _hoisted_669 = { class: "py-3 px-3" }
const _hoisted_670 = ["onUpdate:modelValue", "onChange"]
const _hoisted_671 = {
  key: 1,
  class: "text-amber-400 bg-amber-500/10 border border-amber-500/20 px-2 py-0.5 rounded text-[11px] font-sans"
}
const _hoisted_672 = { class: "py-3 px-3" }
const _hoisted_673 = {
  key: 0,
  class: "space-y-0.5"
}
const _hoisted_674 = { class: "text-rose-400 bg-rose-500/10 border border-rose-500/20 px-2 py-0.5 rounded text-[11px] font-sans font-semibold inline-flex items-center gap-1" }
const _hoisted_675 = ["title"]
const _hoisted_676 = ["title"]
const _hoisted_677 = {
  key: 1,
  class: "text-emerald-400 bg-emerald-500/10 border border-emerald-500/20 px-2 py-0.5 rounded text-[11px] font-sans font-semibold"
}
const _hoisted_678 = { class: "py-3 px-3 text-slate-400 text-[11px]" }
const _hoisted_679 = {
  key: 0,
  class: "text-amber-300"
}
const _hoisted_680 = {
  key: 1,
  class: "text-emerald-400"
}
const _hoisted_681 = { class: "py-3 px-3 text-right space-x-2" }
const _hoisted_682 = ["onClick"]
const _hoisted_683 = ["onClick"]
const _hoisted_684 = ["onClick"]
const _hoisted_685 = ["onClick"]
const _hoisted_686 = ["onClick"]
const _hoisted_687 = { class: "block md:hidden space-y-3" }
const _hoisted_688 = {
  key: 0,
  class: "py-6 text-center text-slate-500 text-xs"
}
const _hoisted_689 = {
  key: 0,
  class: "inline-flex items-center gap-2 text-cyan-400"
}
const _hoisted_690 = { key: 1 }
const _hoisted_691 = { class: "flex items-center justify-between gap-2" }
const _hoisted_692 = { class: "flex items-center gap-1.5 min-w-0" }
const _hoisted_693 = { class: "font-bold text-white text-xs truncate" }
const _hoisted_694 = {
  key: 0,
  class: "text-[9px] text-cyan-400 bg-cyan-500/10 px-1 py-0.2 rounded border border-cyan-500/20 shrink-0"
}
const _hoisted_695 = {
  key: 1,
  class: "text-[9px] text-rose-400 bg-rose-500/10 px-1 py-0.2 rounded border border-rose-500/20 shrink-0"
}
const _hoisted_696 = ["onUpdate:modelValue", "onChange"]
const _hoisted_697 = {
  key: 1,
  class: "text-amber-400 bg-amber-500/10 border border-amber-500/20 px-2 py-0.5 rounded text-xs"
}
const _hoisted_698 = { class: "flex items-center justify-between text-xs text-slate-400 pt-1 border-t border-slate-900" }
const _hoisted_699 = {
  key: 0,
  class: "text-rose-400 text-[11px]"
}
const _hoisted_700 = {
  key: 1,
  class: "text-emerald-400 text-[11px]"
}
const _hoisted_701 = { class: "text-[11px]" }
const _hoisted_702 = {
  key: 0,
  class: "text-amber-300"
}
const _hoisted_703 = {
  key: 1,
  class: "text-emerald-400"
}
const _hoisted_704 = { class: "flex items-center gap-1.5 pt-2 border-t border-slate-900" }
const _hoisted_705 = ["onClick"]
const _hoisted_706 = ["onClick"]
const _hoisted_707 = ["onClick"]
const _hoisted_708 = ["onClick"]
const _hoisted_709 = ["onClick"]
const _hoisted_710 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-5 shadow-xl space-y-4" }
const _hoisted_711 = ["onSubmit"]
const _hoisted_712 = ["onUpdate:modelValue"]
const _hoisted_713 = ["onUpdate:modelValue"]
const _hoisted_714 = ["onUpdate:modelValue"]
const _hoisted_715 = {
  key: 0,
  class: "p-3 rounded-xl bg-amber-500/10 border border-amber-500/20 text-[11px] text-amber-200 space-y-1"
}
const _hoisted_716 = {
  key: 1,
  class: "p-3 rounded-xl bg-slate-950 border border-slate-800 text-[11px] text-slate-300 space-y-1"
}
const _hoisted_717 = { class: "bg-slate-900 border border-slate-800 rounded-2xl p-6 shadow-xl space-y-5" }
const _hoisted_718 = { class: "flex flex-col sm:flex-row sm:items-center justify-between gap-4 pb-4 border-b border-slate-800" }
const _hoisted_719 = { class: "flex items-center gap-2.5 flex-wrap" }
const _hoisted_720 = ["onClick", "disabled"]
const _hoisted_721 = { class: "px-4 py-2.5 bg-slate-800 hover:bg-slate-700 text-cyan-300 border border-slate-700 hover:border-cyan-500/40 text-xs font-semibold rounded-xl transition-all flex items-center gap-1.5 cursor-pointer" }
const _hoisted_722 = ["onChange"]
const _hoisted_723 = { class: "bg-slate-950/90 border border-slate-800 rounded-2xl p-5 space-y-4" }
const _hoisted_724 = { class: "flex items-center justify-between border-b border-slate-800/80 pb-3 flex-wrap gap-2" }
const _hoisted_725 = { class: "flex items-center gap-2.5" }
const _hoisted_726 = { class: "text-sm font-bold text-white flex items-center gap-2" }
const _hoisted_727 = ["onClick", "disabled"]
const _hoisted_728 = { class: "grid grid-cols-1 md:grid-cols-3 gap-4 pt-1 text-xs" }
const _hoisted_729 = { class: "bg-slate-900/80 border border-slate-800 rounded-xl p-3.5 flex items-center justify-between" }
const _hoisted_730 = { class: "relative inline-flex items-center cursor-pointer" }
const _hoisted_731 = ["onUpdate:modelValue"]
const _hoisted_732 = { class: "bg-slate-900/80 border border-slate-800 rounded-xl p-3.5 space-y-1.5" }
const _hoisted_733 = { class: "font-semibold text-white flex items-center justify-between" }
const _hoisted_734 = { class: "text-cyan-400 font-mono" }
const _hoisted_735 = ["onUpdate:modelValue"]
const _hoisted_736 = ["value"]
const _hoisted_737 = ["value"]
const _hoisted_738 = ["value"]
const _hoisted_739 = ["value"]
const _hoisted_740 = ["value"]
const _hoisted_741 = { class: "bg-slate-900/80 border border-slate-800 rounded-xl p-3.5 space-y-1.5" }
const _hoisted_742 = { class: "font-semibold text-white flex items-center justify-between" }
const _hoisted_743 = { class: "text-amber-400 font-mono" }
const _hoisted_744 = ["onUpdate:modelValue"]
const _hoisted_745 = ["value"]
const _hoisted_746 = ["value"]
const _hoisted_747 = ["value"]
const _hoisted_748 = ["value"]
const _hoisted_749 = { class: "flex items-center justify-between text-[11px] text-slate-400 bg-slate-900/40 px-3 py-2 rounded-lg" }
const _hoisted_750 = { class: "text-slate-200 font-mono" }
const _hoisted_751 = { class: "bg-slate-950/90 border border-slate-800 rounded-2xl p-5 space-y-4" }
const _hoisted_752 = { class: "flex flex-col lg:flex-row lg:items-center justify-between border-b border-slate-800/80 pb-3 gap-3" }
const _hoisted_753 = { class: "flex items-center gap-2.5" }
const _hoisted_754 = { class: "text-sm font-bold text-white flex items-center gap-2 flex-wrap" }
const _hoisted_755 = { class: "px-2 py-0.5 rounded-full text-[10px] font-semibold bg-slate-800 text-cyan-300 border border-slate-700" }
const _hoisted_756 = {
  key: 0,
  class: "px-2 py-0.5 rounded-full text-[10px] font-semibold bg-cyan-500/20 text-cyan-300 border border-cyan-500/30 font-mono"
}
const _hoisted_757 = { class: "flex items-center gap-2 flex-wrap" }
const _hoisted_758 = ["onClick", "title"]
const _hoisted_759 = ["onClick", "disabled"]
const _hoisted_760 = ["onClick", "disabled"]
const _hoisted_761 = ["onClick", "disabled"]
const _hoisted_762 = ["onClick", "disabled"]
const _hoisted_763 = {
  key: 0,
  class: "py-8 text-center text-xs text-slate-400"
}
const _hoisted_764 = {
  key: 1,
  class: "py-8 text-center text-xs text-slate-500 bg-slate-900/30 rounded-xl border border-dashed border-slate-800"
}
const _hoisted_765 = {
  key: 2,
  class: "space-y-2.5"
}
const _hoisted_766 = { class: "flex items-center gap-3 min-w-0 flex-1" }
const _hoisted_767 = ["value", "onUpdate:modelValue"]
const _hoisted_768 = { class: "min-w-0 flex-1" }
const _hoisted_769 = { class: "text-xs font-semibold text-white font-mono flex items-center gap-2 flex-wrap" }
const _hoisted_770 = { class: "truncate" }
const _hoisted_771 = { class: "text-[10px] sm:text-[11px] text-slate-400 flex items-center gap-2 sm:gap-3 mt-0.5 flex-wrap" }
const _hoisted_772 = { class: "flex items-center gap-1.5 sm:gap-2 justify-end shrink-0 pt-2 sm:pt-0 border-t sm:border-t-0 border-slate-800/80" }
const _hoisted_773 = ["onClick"]
const _hoisted_774 = ["onClick"]
const _hoisted_775 = ["onClick"]
const _hoisted_776 = { class: "bg-slate-950/90 border border-slate-800 rounded-2xl p-4.5 flex items-center justify-between gap-4 flex-wrap" }
const _hoisted_777 = { class: "flex items-center gap-3" }
const _hoisted_778 = { class: "font-bold text-white text-xs flex items-center gap-2" }
const _hoisted_779 = { class: "text-[10px] font-mono bg-slate-900 text-cyan-400 px-2 py-0.5 rounded-full border border-slate-800" }
const _hoisted_780 = { class: "text-[11px] text-slate-400 mt-0.5" }
const _hoisted_781 = ["onClick"]
const _hoisted_782 = {
  key: 2,
  class: "fixed inset-0 bg-black/75 backdrop-blur-md flex items-center justify-center p-3 sm:p-4 z-50"
}
const _hoisted_783 = { class: "bg-slate-900 border border-slate-800 rounded-2xl sm:rounded-3xl p-4 sm:p-6 max-w-md w-full shadow-2xl space-y-4 relative overflow-hidden" }
const _hoisted_784 = { class: "flex items-center justify-between pb-3.5 border-b border-slate-800" }
const _hoisted_785 = ["onClick"]
const _hoisted_786 = ["onSubmit"]
const _hoisted_787 = ["onUpdate:modelValue"]
const _hoisted_788 = ["onUpdate:modelValue"]
const _hoisted_789 = ["onUpdate:modelValue"]
const _hoisted_790 = { class: "p-3 bg-cyan-500/10 border border-cyan-500/20 rounded-xl text-[11px] text-cyan-300 space-y-1" }
const _hoisted_791 = { class: "text-cyan-200/80 leading-relaxed text-[10px]" }
const _hoisted_792 = { class: "flex items-center justify-end gap-2.5 pt-2" }
const _hoisted_793 = ["onClick"]
const _hoisted_794 = ["disabled"]
const _hoisted_795 = {
  key: 3,
  class: "fixed inset-0 bg-black/75 backdrop-blur-md flex items-center justify-center p-3 sm:p-4 z-50"
}
const _hoisted_796 = { class: "bg-slate-900 border border-slate-800 rounded-2xl sm:rounded-3xl p-4 sm:p-6 max-w-3xl w-full shadow-2xl space-y-4 relative overflow-hidden flex flex-col max-h-[90vh]" }
const _hoisted_797 = { class: "flex items-center justify-between pb-3.5 border-b border-slate-800 shrink-0" }
const _hoisted_798 = ["onClick"]
const _hoisted_799 = { class: "flex items-center justify-end pt-3 border-t border-slate-800 shrink-0" }
const _hoisted_800 = ["onClick"]
const _hoisted_801 = {
  key: 4,
  class: "fixed inset-0 bg-black/75 backdrop-blur-md flex items-center justify-center p-3 sm:p-4 z-50"
}
const _hoisted_802 = { class: "bg-slate-900 border border-slate-800 rounded-2xl sm:rounded-3xl p-4 sm:p-6 max-w-2xl w-full shadow-2xl space-y-4 relative overflow-hidden flex flex-col max-h-[90vh]" }
const _hoisted_803 = { class: "flex items-center justify-between pb-3.5 border-b border-slate-800 shrink-0" }
const _hoisted_804 = ["onClick"]
const _hoisted_805 = { class: "bg-slate-950 p-3 sm:p-3.5 rounded-2xl border border-slate-800 flex flex-col sm:flex-row items-stretch sm:items-center justify-between gap-3 shrink-0 text-xs" }
const _hoisted_806 = { class: "flex items-center justify-between sm:justify-start gap-2 sm:gap-3" }
const _hoisted_807 = { class: "font-mono font-extrabold text-cyan-400 text-xs" }
const _hoisted_808 = { class: "text-slate-300 font-semibold text-xs" }
const _hoisted_809 = { class: "text-slate-400 font-mono text-[10px] sm:text-[11px]" }
const _hoisted_810 = ["onClick", "disabled"]
const _hoisted_811 = {
  key: 0,
  class: "animate-spin text-xs"
}
const _hoisted_812 = { key: 1 }
const _hoisted_813 = { class: "overflow-y-auto custom-scrollbar space-y-3 flex-1 pr-1" }
const _hoisted_814 = { class: "flex flex-col sm:flex-row sm:items-center justify-between gap-2.5" }
const _hoisted_815 = { class: "space-y-1" }
const _hoisted_816 = { class: "flex items-center gap-2 flex-wrap" }
const _hoisted_817 = { class: "font-mono font-bold text-sm text-white" }
const _hoisted_818 = {
  key: 0,
  class: "text-[10px] px-2 py-0.5 rounded-full bg-emerald-500/20 text-emerald-300 border border-emerald-500/40 font-semibold"
}
const _hoisted_819 = {
  key: 1,
  class: "text-[10px] px-2 py-0.5 rounded-full bg-cyan-500/20 text-cyan-300 border border-cyan-500/40 font-semibold flex items-center gap-1"
}
const _hoisted_820 = {
  key: 2,
  class: "text-[10px] px-2 py-0.5 rounded-full bg-slate-900 text-slate-400 border border-slate-800"
}
const _hoisted_821 = { class: "text-[11px] text-slate-500" }
const _hoisted_822 = { class: "text-xs text-slate-300 font-semibold" }
const _hoisted_823 = { class: "shrink-0 flex items-center gap-2" }
const _hoisted_824 = {
  key: 0,
  type: "button",
  disabled: "",
  class: "px-3.5 py-1.5 bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 text-xs font-semibold rounded-xl cursor-default flex items-center gap-1"
}
const _hoisted_825 = {
  key: 1,
  type: "button",
  disabled: "",
  title: "请在服务器使用 install.sh 更新，或更新容器镜像",
  class: "px-3.5 py-1.5 bg-slate-900 border border-slate-800 text-slate-400 text-xs font-semibold rounded-xl cursor-default flex items-center gap-1"
}
const _hoisted_826 = {
  key: 0,
  class: "flex flex-wrap gap-1.5 pt-1"
}
const _hoisted_827 = { class: "pt-1" }
const _hoisted_828 = ["onClick"]
const _hoisted_829 = ["innerHTML"]
const _hoisted_830 = { class: "grid grid-cols-3 gap-2 pt-2 border-t border-slate-800 text-center text-xs shrink-0" }
const _hoisted_831 = ["href"]
const _hoisted_832 = ["href"]
const _hoisted_833 = ["href"]
const _hoisted_834 = {
  key: 5,
  class: "fixed inset-0 bg-black/70 backdrop-blur-sm flex items-center justify-center p-3 sm:p-4 z-50"
}
const _hoisted_835 = { class: "bg-slate-900 border border-slate-800 rounded-2xl sm:rounded-3xl p-4 sm:p-6 max-w-md w-full shadow-2xl space-y-4" }
const _hoisted_836 = { class: "flex items-center justify-between pb-3 border-b border-slate-800" }
const _hoisted_837 = { class: "flex items-center gap-2.5" }
const _hoisted_838 = { class: "text-base font-bold text-white" }
const _hoisted_839 = ["onClick"]
const _hoisted_840 = ["onSubmit"]
const _hoisted_841 = { class: "space-y-2" }
const _hoisted_842 = { class: "grid grid-cols-3 gap-2" }
const _hoisted_843 = ["onClick"]
const _hoisted_844 = ["onClick"]
const _hoisted_845 = ["onClick"]
const _hoisted_846 = ["onClick"]
const _hoisted_847 = ["onClick"]
const _hoisted_848 = ["onClick"]
const _hoisted_849 = ["onClick"]
const _hoisted_850 = {
  key: 0,
  class: "pt-1"
}
const _hoisted_851 = ["onUpdate:modelValue"]
const _hoisted_852 = { class: "space-y-1" }
const _hoisted_853 = ["onUpdate:modelValue"]
const _hoisted_854 = { class: "bg-slate-950 p-3.5 rounded-2xl border border-slate-800/80 space-y-2 text-xs" }
const _hoisted_855 = { class: "flex items-center justify-between text-slate-300 font-semibold" }
const _hoisted_856 = { class: "font-mono text-cyan-300" }
const _hoisted_857 = { class: "text-[11px] text-slate-400 leading-relaxed border-t border-slate-900 pt-2 space-y-1" }
const _hoisted_858 = { key: 0 }
const _hoisted_859 = { key: 1 }
const _hoisted_860 = { class: "flex items-center justify-end gap-2 pt-2 border-t border-slate-800" }
const _hoisted_861 = ["onClick"]
const _hoisted_862 = {
  key: 6,
  class: "fixed inset-0 bg-black/70 backdrop-blur-sm flex items-center justify-center p-3 sm:p-4 z-50"
}
const _hoisted_863 = { class: "bg-slate-900 border border-slate-800 rounded-2xl sm:rounded-3xl p-4 sm:p-6 max-w-md w-full shadow-2xl space-y-4" }
const _hoisted_864 = { class: "flex items-center justify-between pb-3 border-b border-slate-800" }
const _hoisted_865 = { class: "flex items-center gap-2.5" }
const _hoisted_866 = { class: "text-base font-bold text-white" }
const _hoisted_867 = ["onClick"]
const _hoisted_868 = ["onSubmit"]
const _hoisted_869 = { class: "flex items-center justify-between bg-slate-950 p-3 rounded-2xl border border-slate-800/80" }
const _hoisted_870 = ["onClick"]
const _hoisted_871 = { class: "relative" }
const _hoisted_872 = ["onUpdate:modelValue", "type"]
const _hoisted_873 = ["onClick"]
const _hoisted_874 = { class: "relative" }
const _hoisted_875 = ["onUpdate:modelValue", "type"]
const _hoisted_876 = ["onClick"]
const _hoisted_877 = { class: "flex items-center justify-end gap-2 pt-2 border-t border-slate-800" }
const _hoisted_878 = ["onClick"]
const _hoisted_879 = ["disabled"]
const _hoisted_880 = {
  key: 0,
  class: "animate-spin w-3.5 h-3.5",
  fill: "none",
  viewBox: "0 0 24 24"
}
const _hoisted_881 = {
  key: 7,
  class: "fixed inset-0 bg-black/70 backdrop-blur-sm flex items-center justify-center p-3 sm:p-4 z-50"
}
const _hoisted_882 = { class: "bg-slate-900 border border-slate-800 rounded-2xl sm:rounded-3xl p-4 sm:p-6 max-w-md w-full shadow-2xl space-y-4" }
const _hoisted_883 = { class: "flex items-center justify-between pb-3 border-b border-slate-800" }
const _hoisted_884 = { class: "text-base font-bold text-white flex items-center gap-2" }
const _hoisted_885 = ["onClick"]
const _hoisted_886 = ["onSubmit"]
const _hoisted_887 = { class: "relative" }
const _hoisted_888 = ["onUpdate:modelValue", "type"]
const _hoisted_889 = ["onClick", "title"]
const _hoisted_890 = {
  key: 0,
  class: "w-3.5 h-3.5",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_891 = {
  key: 1,
  class: "w-3.5 h-3.5",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_892 = { class: "relative" }
const _hoisted_893 = ["onUpdate:modelValue", "type"]
const _hoisted_894 = ["onClick", "title"]
const _hoisted_895 = {
  key: 0,
  class: "w-3.5 h-3.5",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_896 = {
  key: 1,
  class: "w-3.5 h-3.5",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_897 = { class: "relative" }
const _hoisted_898 = ["onUpdate:modelValue", "type"]
const _hoisted_899 = ["onClick", "title"]
const _hoisted_900 = {
  key: 0,
  class: "w-3.5 h-3.5",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_901 = {
  key: 1,
  class: "w-3.5 h-3.5",
  fill: "none",
  stroke: "currentColor",
  viewBox: "0 0 24 24"
}
const _hoisted_902 = { class: "flex items-center justify-end gap-2 pt-2 border-t border-slate-800" }
const _hoisted_903 = ["onClick"]
const _hoisted_904 = {
  key: 8,
  class: "fixed inset-0 bg-black/70 backdrop-blur-sm flex items-center justify-center p-3 sm:p-4 z-50"
}
const _hoisted_905 = { class: "bg-slate-900 border border-slate-800 rounded-2xl sm:rounded-3xl p-4 sm:p-6 max-w-lg w-full shadow-2xl max-h-[90vh] flex flex-col overflow-hidden" }
const _hoisted_906 = { class: "flex items-center justify-between pb-3 border-b border-slate-800 shrink-0" }
const _hoisted_907 = { class: "text-base font-bold text-white flex items-center gap-2" }
const _hoisted_908 = ["onClick"]
const _hoisted_909 = ["onSubmit"]
const _hoisted_910 = { class: "flex-1 overflow-y-auto custom-scrollbar pr-1.5 space-y-3.5 py-1" }
const _hoisted_911 = ["onUpdate:modelValue"]
const _hoisted_912 = ["onUpdate:modelValue"]
const _hoisted_913 = { class: "grid grid-cols-1 sm:grid-cols-2 gap-3" }
const _hoisted_914 = ["onUpdate:modelValue"]
const _hoisted_915 = ["onUpdate:modelValue"]
const _hoisted_916 = ["value"]
const _hoisted_917 = ["value"]
const _hoisted_918 = ["value"]
const _hoisted_919 = ["value"]
const _hoisted_920 = ["value"]
const _hoisted_921 = ["value"]
const _hoisted_922 = ["value"]
const _hoisted_923 = { class: "flex items-center justify-between bg-slate-950 p-3 rounded-xl border border-slate-800" }
const _hoisted_924 = { class: "text-xs font-semibold text-white flex items-center gap-2" }
const _hoisted_925 = ["onClick"]
const _hoisted_926 = { class: "space-y-1.5" }
const _hoisted_927 = { class: "flex items-center justify-between" }
const _hoisted_928 = { class: "text-xs text-slate-400 font-semibold flex items-center gap-1.5" }
const _hoisted_929 = {
  key: 0,
  class: "text-[10px] text-emerald-400 bg-emerald-500/10 px-1.5 py-0.2 rounded border border-emerald-500/20 font-normal"
}
const _hoisted_930 = { class: "relative flex items-center" }
const _hoisted_931 = ["onUpdate:modelValue"]
const _hoisted_932 = { class: "absolute right-2 flex items-center gap-1 z-20" }
const _hoisted_933 = ["onClick"]
const _hoisted_934 = { class: "flex items-center justify-between gap-1 pt-1 flex-wrap text-[11px]" }
const _hoisted_935 = { class: "flex items-center gap-1 flex-wrap" }
const _hoisted_936 = ["onClick"]
const _hoisted_937 = ["onClick"]
const _hoisted_938 = ["onClick"]
const _hoisted_939 = ["onClick"]
const _hoisted_940 = ["onClick"]
const _hoisted_941 = ["onUpdate:modelValue"]
const _hoisted_942 = {
  key: 0,
  class: "p-3.5 bg-slate-950 rounded-2xl border border-slate-800 space-y-2.5 text-xs"
}
const _hoisted_943 = { class: "flex items-center justify-between text-emerald-400 font-semibold flex-wrap gap-1" }
const _hoisted_944 = { class: "flex items-center gap-1.5" }
const _hoisted_945 = {
  key: 0,
  class: "text-[10px] bg-slate-800 text-cyan-300 px-2 py-0.5 rounded-md border border-slate-700"
}
const _hoisted_946 = {
  key: 0,
  class: "flex items-center gap-1.5 flex-wrap"
}
const _hoisted_947 = { class: "text-cyan-400 font-mono text-[10px]" }
const _hoisted_948 = {
  key: 1,
  class: "text-[11px] text-cyan-300 flex items-center justify-between flex-wrap gap-1 pt-1 border-t border-slate-900"
}
const _hoisted_949 = {
  key: 0,
  class: "text-amber-300 font-mono"
}
const _hoisted_950 = {
  key: 1,
  class: "text-emerald-400"
}
const _hoisted_951 = {
  key: 2,
  class: "space-y-1.5 pt-1 border-t border-slate-900"
}
const _hoisted_952 = { class: "grid grid-cols-1 gap-1 max-h-36 overflow-y-auto pr-1" }
const _hoisted_953 = { class: "font-mono text-slate-200 truncate flex-1 flex items-center gap-1.5" }
const _hoisted_954 = { class: "flex items-center gap-1 shrink-0" }
const _hoisted_955 = {
  key: 0,
  class: "text-[10px] bg-slate-800 text-slate-300 px-1.5 py-0.2 rounded border border-slate-700"
}
const _hoisted_956 = { class: "text-[9px] uppercase font-bold text-cyan-400 bg-cyan-500/10 px-1.5 py-0.2 rounded border border-cyan-500/20" }
const _hoisted_957 = { class: "flex items-center justify-between pt-3 border-t border-slate-800 gap-2 shrink-0 mt-3" }
const _hoisted_958 = ["onClick", "disabled"]
const _hoisted_959 = { class: "flex items-center gap-2" }
const _hoisted_960 = ["onClick"]
const _hoisted_961 = {
  key: 9,
  class: "fixed inset-0 bg-black/70 backdrop-blur-sm flex items-center justify-center p-3 sm:p-4 z-50"
}
const _hoisted_962 = { class: "bg-slate-900 border border-slate-800 rounded-2xl sm:rounded-3xl p-4 sm:p-6 max-w-2xl w-full shadow-2xl space-y-4 max-h-[90vh] flex flex-col" }
const _hoisted_963 = { class: "flex items-center justify-between pb-3 border-b border-slate-800" }
const _hoisted_964 = ["onClick"]
const _hoisted_965 = { class: "flex-1 min-h-[260px] flex flex-col" }
const _hoisted_966 = ["onUpdate:modelValue"]
const _hoisted_967 = { class: "flex items-center justify-between pt-2 border-t border-slate-800" }
const _hoisted_968 = { class: "flex items-center gap-2" }
const _hoisted_969 = ["onClick"]
const _hoisted_970 = ["onClick"]

return function render(_ctx, _cache) {
  with (_ctx) {
    const { createCommentVNode: _createCommentVNode, createElementVNode: _createElementVNode, openBlock: _openBlock, createElementBlock: _createElementBlock, normalizeClass: _normalizeClass, vModelText: _vModelText, withDirectives: _withDirectives, vModelDynamic: _vModelDynamic, withModifiers: _withModifiers, Fragment: _Fragment, toDisplayString: _toDisplayString, createTextVNode: _createTextVNode, vShow: _vShow, normalizeStyle: _normalizeStyle, renderList: _renderList, vModelSelect: _vModelSelect, vModelCheckbox: _vModelCheckbox, resolveComponent: _resolveComponent, createVNode: _createVNode, createStaticVNode: _createStaticVNode } = _Vue

    const _component_rule_section_card = _resolveComponent("rule-section-card")

    return (_openBlock(), _createElementBlock(_Fragment, null, [
      _createCommentVNode(" 登录 / 注册界面 "),
      (!isLoggedIn)
        ? (_openBlock(), _createElementBlock("div", _hoisted_1, [
            _createElementVNode("div", _hoisted_2, [
              _cache[15] || (_cache[15] = _createStaticVNode("<div class=\"absolute -top-24 -right-24 w-48 h-48 bg-cyan-500/10 rounded-full blur-3xl pointer-events-none\"></div><div class=\"absolute -bottom-24 -left-24 w-48 h-48 bg-blue-600/10 rounded-full blur-3xl pointer-events-none\"></div><div class=\"flex items-center gap-3.5 mb-6\"><div class=\"w-12 h-12 bg-gradient-to-tr from-cyan-500 to-blue-600 rounded-2xl flex items-center justify-center shadow-lg shadow-cyan-500/25\"><svg class=\"w-6 h-6 text-white\" fill=\"none\" stroke=\"currentColor\" viewBox=\"0 0 24 24\"><path stroke-linecap=\"round\" stroke-linejoin=\"round\" stroke-width=\"2\" d=\"M13 10V3L4 14h7v7l9-11h-7z\"></path></svg></div><div><h1 class=\"text-xl font-bold text-white tracking-wide\">Clash Sub Hub</h1><p class=\"text-xs text-slate-400\">多订阅聚合 · 配额状态展示 · 规则覆写中台</p></div></div>", 3)),
              _createCommentVNode(" 登录 / 注册 切换选项卡 "),
              (systemSettings.allowRegistration)
                ? (_openBlock(), _createElementBlock("div", _hoisted_3, [
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (switchAuthMode('login')),
                      class: _normalizeClass([authMode === 'login' ? 'bg-slate-800 text-cyan-400 font-semibold shadow-sm' : 'text-slate-400 hover:text-white', "flex-1 py-1.5 text-xs rounded-lg transition-all cursor-pointer text-center"])
                    }, " 用户登录 ", 10 /* CLASS, PROPS */, _hoisted_4),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (switchAuthMode('register')),
                      class: _normalizeClass([authMode === 'register' ? 'bg-slate-800 text-cyan-400 font-semibold shadow-sm' : 'text-slate-400 hover:text-white', "flex-1 py-1.5 text-xs rounded-lg transition-all cursor-pointer text-center"])
                    }, " 注册新账号 ", 10 /* CLASS, PROPS */, _hoisted_5)
                  ]))
                : _createCommentVNode("v-if", true),
              _createCommentVNode(" 登录表单 "),
              (authMode === 'login')
                ? (_openBlock(), _createElementBlock("form", {
                    key: 1,
                    onSubmit: _withModifiers(login, ["prevent"]),
                    class: "space-y-4"
                  }, [
                    _createElementVNode("div", null, [
                      _cache[0] || (_cache[0] = _createElementVNode("label", {
                        for: "login-username",
                        class: "block text-xs font-semibold text-slate-400 uppercase tracking-wider mb-1.5"
                      }, "用户名", -1 /* CACHED */)),
                      _withDirectives(_createElementVNode("input", {
                        id: "login-username",
                        name: "username",
                        autocomplete: "username",
                        "onUpdate:modelValue": $event => ((usernameInput) = $event),
                        type: "text",
                        placeholder: "请输入用户名",
                        maxlength: "64",
                        class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-4 py-3 text-sm text-white focus:outline-none focus:border-cyan-500 transition-colors",
                        autofocus: "",
                        required: ""
                      }, null, 8 /* PROPS */, _hoisted_7), [
                        [_vModelText, usernameInput]
                      ])
                    ]),
                    _createElementVNode("div", null, [
                      _cache[3] || (_cache[3] = _createElementVNode("label", {
                        for: "login-password",
                        class: "block text-xs font-semibold text-slate-400 uppercase tracking-wider mb-1.5"
                      }, "密码", -1 /* CACHED */)),
                      _createElementVNode("div", _hoisted_8, [
                        _withDirectives(_createElementVNode("input", {
                          id: "login-password",
                          name: "password",
                          autocomplete: "current-password",
                          "onUpdate:modelValue": $event => ((passwordInput) = $event),
                          type: showLoginPassword ? 'text' : 'password',
                          placeholder: "请输入密码",
                          maxlength: "72",
                          class: "w-full bg-slate-950 border border-slate-800 rounded-xl pl-4 pr-11 py-3 text-sm text-white focus:outline-none focus:border-cyan-500 transition-colors",
                          required: ""
                        }, null, 8 /* PROPS */, _hoisted_9), [
                          [_vModelDynamic, passwordInput]
                        ]),
                        _createElementVNode("button", {
                          type: "button",
                          onClick: $event => (showLoginPassword = !showLoginPassword),
                          class: "absolute right-3 top-1/2 -translate-y-1/2 text-slate-500 hover:text-slate-200 transition-colors p-1 cursor-pointer",
                          title: showLoginPassword ? '隐藏密码' : '显示密码'
                        }, [
                          (!showLoginPassword)
                            ? (_openBlock(), _createElementBlock("svg", _hoisted_11, [...(_cache[1] || (_cache[1] = [
                                _createElementVNode("path", {
                                  "stroke-linecap": "round",
                                  "stroke-linejoin": "round",
                                  "stroke-width": "2",
                                  d: "M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                                }, null, -1 /* CACHED */),
                                _createElementVNode("path", {
                                  "stroke-linecap": "round",
                                  "stroke-linejoin": "round",
                                  "stroke-width": "2",
                                  d: "M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"
                                }, null, -1 /* CACHED */)
                              ]))]))
                            : (_openBlock(), _createElementBlock("svg", _hoisted_12, [...(_cache[2] || (_cache[2] = [
                                _createElementVNode("path", {
                                  "stroke-linecap": "round",
                                  "stroke-linejoin": "round",
                                  "stroke-width": "2",
                                  d: "M13.875 18.825A10.05 10.05 0 0112 19c-4.478 0-8.268-2.943-9.543-7a9.97 9.97 0 011.563-3.029m5.858.908a3 3 0 114.243 4.243M9.878 9.878l4.242 4.242M9.88 9.88l-3.29-3.29m7.532 7.532l3.29 3.29M3 3l18 18"
                                }, null, -1 /* CACHED */)
                              ]))]))
                        ], 8 /* PROPS */, _hoisted_10)
                      ])
                    ]),
                    _createElementVNode("button", {
                      type: "submit",
                      disabled: loading,
                      class: "w-full mt-2 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 disabled:opacity-50 text-white font-medium py-3 rounded-xl transition-all shadow-lg shadow-cyan-500/25 flex items-center justify-center gap-2 cursor-pointer"
                    }, [
                      loading
                        ? (_openBlock(), _createElementBlock("span", _hoisted_14, "登录中..."))
                        : (_openBlock(), _createElementBlock("span", _hoisted_15, "立即登录"))
                    ], 8 /* PROPS */, _hoisted_13)
                  ], 40 /* PROPS, NEED_HYDRATION */, _hoisted_6))
                : (_openBlock(), _createElementBlock(_Fragment, { key: 2 }, [
                    _createCommentVNode(" 注册表单 "),
                    _createElementVNode("form", {
                      onSubmit: _withModifiers(register, ["prevent"]),
                      class: "space-y-4"
                    }, [
                      _createElementVNode("div", null, [
                        _cache[4] || (_cache[4] = _createElementVNode("label", {
                          for: "register-username",
                          class: "block text-xs font-semibold text-slate-400 uppercase tracking-wider mb-1.5"
                        }, "设置用户名", -1 /* CACHED */)),
                        _withDirectives(_createElementVNode("input", {
                          id: "register-username",
                          name: "username",
                          autocomplete: "username",
                          "onUpdate:modelValue": $event => ((usernameInput) = $event),
                          type: "text",
                          placeholder: "3-64 位 ASCII 字母、数字或 _-.@",
                          minlength: "3",
                          maxlength: "64",
                          pattern: "[A-Za-z0-9_@.-]+",
                          class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-4 py-3 text-sm text-white focus:outline-none focus:border-cyan-500 transition-colors",
                          autofocus: "",
                          required: ""
                        }, null, 8 /* PROPS */, _hoisted_17), [
                          [_vModelText, usernameInput]
                        ])
                      ]),
                      _createElementVNode("div", null, [
                        _cache[7] || (_cache[7] = _createElementVNode("label", {
                          for: "register-password",
                          class: "block text-xs font-semibold text-slate-400 uppercase tracking-wider mb-1.5"
                        }, "设置密码", -1 /* CACHED */)),
                        _createElementVNode("div", _hoisted_18, [
                          _withDirectives(_createElementVNode("input", {
                            id: "register-password",
                            name: "password",
                            autocomplete: "new-password",
                            "onUpdate:modelValue": $event => ((passwordInput) = $event),
                            type: showRegisterPassword ? 'text' : 'password',
                            placeholder: "至少 12 位字符",
                            maxlength: "72",
                            class: "w-full bg-slate-950 border border-slate-800 rounded-xl pl-4 pr-11 py-3 text-sm text-white focus:outline-none focus:border-cyan-500 transition-colors",
                            required: ""
                          }, null, 8 /* PROPS */, _hoisted_19), [
                            [_vModelDynamic, passwordInput]
                          ]),
                          _createElementVNode("button", {
                            type: "button",
                            onClick: $event => (showRegisterPassword = !showRegisterPassword),
                            class: "absolute right-3 top-1/2 -translate-y-1/2 text-slate-500 hover:text-slate-200 transition-colors p-1 cursor-pointer",
                            title: showRegisterPassword ? '隐藏密码' : '显示密码'
                          }, [
                            (!showRegisterPassword)
                              ? (_openBlock(), _createElementBlock("svg", _hoisted_21, [...(_cache[5] || (_cache[5] = [
                                  _createElementVNode("path", {
                                    "stroke-linecap": "round",
                                    "stroke-linejoin": "round",
                                    "stroke-width": "2",
                                    d: "M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                                  }, null, -1 /* CACHED */),
                                  _createElementVNode("path", {
                                    "stroke-linecap": "round",
                                    "stroke-linejoin": "round",
                                    "stroke-width": "2",
                                    d: "M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"
                                  }, null, -1 /* CACHED */)
                                ]))]))
                              : (_openBlock(), _createElementBlock("svg", _hoisted_22, [...(_cache[6] || (_cache[6] = [
                                  _createElementVNode("path", {
                                    "stroke-linecap": "round",
                                    "stroke-linejoin": "round",
                                    "stroke-width": "2",
                                    d: "M13.875 18.825A10.05 10.05 0 0112 19c-4.478 0-8.268-2.943-9.543-7a9.97 9.97 0 011.563-3.029m5.858.908a3 3 0 114.243 4.243M9.878 9.878l4.242 4.242M9.88 9.88l-3.29-3.29m7.532 7.532l3.29 3.29M3 3l18 18"
                                  }, null, -1 /* CACHED */)
                                ]))]))
                          ], 8 /* PROPS */, _hoisted_20)
                        ])
                      ]),
                      _createElementVNode("div", null, [
                        _cache[10] || (_cache[10] = _createElementVNode("label", {
                          for: "register-password-confirm",
                          class: "block text-xs font-semibold text-slate-400 uppercase tracking-wider mb-1.5"
                        }, "确认密码", -1 /* CACHED */)),
                        _createElementVNode("div", _hoisted_23, [
                          _withDirectives(_createElementVNode("input", {
                            id: "register-password-confirm",
                            name: "password-confirm",
                            autocomplete: "new-password",
                            "onUpdate:modelValue": $event => ((registerPasswordConfirm) = $event),
                            type: showRegisterConfirmPassword ? 'text' : 'password',
                            placeholder: "再次输入密码确认",
                            maxlength: "72",
                            class: "w-full bg-slate-950 border border-slate-800 rounded-xl pl-4 pr-11 py-3 text-sm text-white focus:outline-none focus:border-cyan-500 transition-colors",
                            required: ""
                          }, null, 8 /* PROPS */, _hoisted_24), [
                            [_vModelDynamic, registerPasswordConfirm]
                          ]),
                          _createElementVNode("button", {
                            type: "button",
                            onClick: $event => (showRegisterConfirmPassword = !showRegisterConfirmPassword),
                            class: "absolute right-3 top-1/2 -translate-y-1/2 text-slate-500 hover:text-slate-200 transition-colors p-1 cursor-pointer",
                            title: showRegisterConfirmPassword ? '隐藏密码' : '显示密码'
                          }, [
                            (!showRegisterConfirmPassword)
                              ? (_openBlock(), _createElementBlock("svg", _hoisted_26, [...(_cache[8] || (_cache[8] = [
                                  _createElementVNode("path", {
                                    "stroke-linecap": "round",
                                    "stroke-linejoin": "round",
                                    "stroke-width": "2",
                                    d: "M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                                  }, null, -1 /* CACHED */),
                                  _createElementVNode("path", {
                                    "stroke-linecap": "round",
                                    "stroke-linejoin": "round",
                                    "stroke-width": "2",
                                    d: "M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"
                                  }, null, -1 /* CACHED */)
                                ]))]))
                              : (_openBlock(), _createElementBlock("svg", _hoisted_27, [...(_cache[9] || (_cache[9] = [
                                  _createElementVNode("path", {
                                    "stroke-linecap": "round",
                                    "stroke-linejoin": "round",
                                    "stroke-width": "2",
                                    d: "M13.875 18.825A10.05 10.05 0 0112 19c-4.478 0-8.268-2.943-9.543-7a9.97 9.97 0 011.563-3.029m5.858.908a3 3 0 114.243 4.243M9.878 9.878l4.242 4.242M9.88 9.88l-3.29-3.29m7.532 7.532l3.29 3.29M3 3l18 18"
                                  }, null, -1 /* CACHED */)
                                ]))]))
                          ], 8 /* PROPS */, _hoisted_25)
                        ])
                      ]),
                      _cache[11] || (_cache[11] = _createElementVNode("p", { class: "text-[11px] text-slate-500" }, "💡 注册后默认获得个人规则与独立订阅管理权限；管理员可在后台随时调整权限。", -1 /* CACHED */)),
                      _createElementVNode("button", {
                        type: "submit",
                        disabled: loading,
                        class: "w-full mt-2 bg-gradient-to-r from-emerald-500 to-teal-600 hover:from-emerald-400 hover:to-teal-500 disabled:opacity-50 text-white font-medium py-3 rounded-xl transition-all shadow-lg shadow-emerald-500/25 flex items-center justify-center gap-2 cursor-pointer"
                      }, [
                        loading
                          ? (_openBlock(), _createElementBlock("span", _hoisted_29, "注册中..."))
                          : (_openBlock(), _createElementBlock("span", _hoisted_30, "立即注册并开始使用"))
                      ], 8 /* PROPS */, _hoisted_28)
                    ], 40 /* PROPS, NEED_HYDRATION */, _hoisted_16)
                  ], 2112 /* STABLE_FRAGMENT, DEV_ROOT_FRAGMENT */)),
              _createCommentVNode(" 分隔线与免登录浏览器本地工作台入口 "),
              _cache[16] || (_cache[16] = _createStaticVNode("<div class=\"relative my-5\"><div class=\"absolute inset-0 flex items-center\"><div class=\"w-full border-t border-slate-800\"></div></div><div class=\"relative flex justify-center text-[11px]\"><span class=\"bg-slate-900 px-3 text-slate-500 font-medium\">或者 免登录直接使用</span></div></div>", 1)),
              _createElementVNode("div", _hoisted_31, [
                _createElementVNode("button", {
                  type: "button",
                  onClick: $event => {enterGuestOfflineMode(); activeTab = 'converter';},
                  class: "bg-slate-950 hover:bg-slate-800 text-cyan-300 border border-cyan-500/30 hover:border-cyan-500/60 font-semibold py-2.5 px-3 rounded-xl transition-all shadow-lg shadow-cyan-500/10 flex items-center justify-center gap-1.5 cursor-pointer text-xs group"
                }, [...(_cache[12] || (_cache[12] = [
                  _createElementVNode("span", { class: "text-base group-hover:scale-110 transition-transform" }, "🔄", -1 /* CACHED */),
                  _createElementVNode("span", null, "通用订阅转换", -1 /* CACHED */)
                ]))], 8 /* PROPS */, _hoisted_32),
                _createElementVNode("button", {
                  type: "button",
                  onClick: $event => {enterGuestOfflineMode(); activeTab = 'subs';},
                  class: "bg-slate-950 hover:bg-slate-800 text-emerald-300 border border-emerald-500/30 hover:border-emerald-500/60 font-semibold py-2.5 px-3 rounded-xl transition-all shadow-lg shadow-emerald-500/10 flex items-center justify-center gap-1.5 cursor-pointer text-xs group"
                }, [...(_cache[13] || (_cache[13] = [
                  _createElementVNode("span", { class: "text-base group-hover:scale-110 transition-transform" }, "🛡️", -1 /* CACHED */),
                  _createElementVNode("span", null, "浏览器本地工作台", -1 /* CACHED */)
                ]))], 8 /* PROPS */, _hoisted_33)
              ]),
              _cache[17] || (_cache[17] = _createElementVNode("p", { class: "text-[10px] text-slate-500 text-center mt-2" }, "无需注册账号 · 随开随转 · 不写入账号配置", -1 /* CACHED */)),
              _createElementVNode("div", _hoisted_34, [
                _createElementVNode("button", {
                  type: "button",
                  onClick: $event => (showBoundaryModal = true),
                  class: "text-[11px] text-cyan-400 hover:text-cyan-300 transition-colors flex items-center gap-1 cursor-pointer font-medium"
                }, [...(_cache[14] || (_cache[14] = [
                  _createElementVNode("span", null, "⚖️ 浏览器本地模式 vs 账号云端模式 功能边界对照表", -1 /* CACHED */)
                ]))], 8 /* PROPS */, _hoisted_35)
              ])
            ])
          ]))
        : (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
            _createCommentVNode(" 主管理控制台 "),
            _createElementVNode("div", _hoisted_36, [
              _createCommentVNode(" 顶部导航栏 "),
              _createElementVNode("header", _hoisted_37, [
                _createElementVNode("div", _hoisted_38, [
                  _createCommentVNode(" Logo & 品牌版本区 "),
                  _createElementVNode("div", _hoisted_39, [
                    _cache[20] || (_cache[20] = _createElementVNode("div", { class: "w-8 h-8 sm:w-10 sm:h-10 bg-gradient-to-tr from-cyan-500 to-blue-600 rounded-xl sm:rounded-2xl flex items-center justify-center shadow-md shadow-cyan-500/25 shrink-0" }, [
                      _createElementVNode("svg", {
                        class: "w-4 h-4 sm:w-5 sm:h-5 text-white",
                        fill: "none",
                        stroke: "currentColor",
                        viewBox: "0 0 24 24"
                      }, [
                        _createElementVNode("path", {
                          "stroke-linecap": "round",
                          "stroke-linejoin": "round",
                          "stroke-width": "2",
                          d: "M13 10V3L4 14h7v7l9-11h-7z"
                        })
                      ])
                    ], -1 /* CACHED */)),
                    _createElementVNode("div", _hoisted_40, [
                      _createElementVNode("div", _hoisted_41, [
                        _cache[18] || (_cache[18] = _createElementVNode("span", { class: "font-bold text-white tracking-wide text-xs sm:text-sm leading-none whitespace-nowrap" }, "Sub Hub", -1 /* CACHED */)),
                        _createElementVNode("button", {
                          onClick: openVersionModal,
                          class: "hidden sm:flex text-[10px] px-1.5 py-0.5 rounded bg-cyan-500/10 hover:bg-cyan-500/20 text-cyan-400 border border-cyan-500/20 font-mono transition-all cursor-pointer leading-tight items-center gap-1",
                          title: "点击查看版本与手动检查更新"
                        }, [
                          _createElementVNode("span", null, "v" + _toDisplayString(versionInfo.currentVersion || '2.0.0'), 1 /* TEXT */)
                        ], 8 /* PROPS */, _hoisted_42)
                      ]),
                      _createElementVNode("div", _hoisted_43, [
                        _createElementVNode("a", {
                          href: versionInfo.repoUrl || 'https://github.com/wm1634208243/sub-hub',
                          target: "_blank",
                          class: "text-[10px] text-slate-400 hover:text-cyan-300 flex items-center gap-1 transition-colors group",
                          title: "⭐️ 前往 GitHub 仓库并 Star 支持"
                        }, [...(_cache[19] || (_cache[19] = [
                          _createElementVNode("svg", {
                            class: "w-3 h-3 text-slate-500 group-hover:text-cyan-300 transition-colors",
                            fill: "currentColor",
                            viewBox: "0 0 24 24"
                          }, [
                            _createElementVNode("path", {
                              "fill-rule": "evenodd",
                              "clip-rule": "evenodd",
                              d: "M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0112 6.844c.85.004 1.705.115 2.504.337 1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.019 10.019 0 0022 12.017C22 6.484 17.522 2 12 2z"
                            })
                          ], -1 /* CACHED */),
                          _createElementVNode("span", { class: "font-mono" }, "GitHub", -1 /* CACHED */)
                        ]))], 8 /* PROPS */, _hoisted_44)
                      ])
                    ])
                  ]),
                  _createCommentVNode(" 右侧操作栏 (防折行，精简排版) "),
                  _createElementVNode("div", _hoisted_45, [
                    _createCommentVNode(" 导入/导出 工具胶囊 (桌面端) "),
                    _createElementVNode("div", _hoisted_46, [
                      _createElementVNode("button", {
                        onClick: openJsImportModal,
                        class: "px-2 py-1 text-cyan-400 hover:text-cyan-300 hover:bg-slate-900 rounded-lg text-xs font-medium whitespace-nowrap flex items-center gap-1 transition-all cursor-pointer",
                        title: "从外部 JS 脚本提取规则导入 GUI"
                      }, [...(_cache[21] || (_cache[21] = [
                        _createElementVNode("span", null, "📥 导入 JS", -1 /* CACHED */)
                      ]))], 8 /* PROPS */, _hoisted_47),
                      _cache[24] || (_cache[24] = _createElementVNode("span", { class: "text-slate-800" }, "|", -1 /* CACHED */)),
                      _createElementVNode("button", {
                        onClick: exportConfigJson,
                        class: "px-2 py-1 text-slate-400 hover:text-white hover:bg-slate-900 rounded-lg text-xs whitespace-nowrap flex items-center gap-1 transition-all cursor-pointer",
                        title: "导出配置文件备份"
                      }, [...(_cache[22] || (_cache[22] = [
                        _createElementVNode("span", null, "备份", -1 /* CACHED */)
                      ]))], 8 /* PROPS */, _hoisted_48),
                      _createElementVNode("label", _hoisted_49, [
                        _cache[23] || (_cache[23] = _createElementVNode("span", null, "恢复", -1 /* CACHED */)),
                        _createElementVNode("input", {
                          type: "file",
                          accept: ".json",
                          onChange: importConfigJson,
                          class: "hidden"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_50)
                      ])
                    ]),
                    _createCommentVNode(" 访客专属：一键注册并同步至云端按钮 "),
                    (currentUser.isGuest && systemSettings.allowRegistration)
                      ? (_openBlock(), _createElementBlock("button", {
                          key: 0,
                          onClick: $event => (showPromoteModal = true),
                          class: "hidden sm:flex items-center gap-1 px-2.5 py-1.5 bg-gradient-to-r from-cyan-500/20 to-blue-500/20 hover:from-cyan-500/30 hover:to-blue-500/30 border border-cyan-500/40 text-cyan-300 text-xs font-semibold rounded-xl transition-all cursor-pointer shadow-sm",
                          title: "将当前本地配置一键升级为云端账号"
                        }, [...(_cache[25] || (_cache[25] = [
                          _createElementVNode("span", null, "☁️ 同步云端", -1 /* CACHED */)
                        ]))], 8 /* PROPS */, _hoisted_51))
                      : _createCommentVNode("v-if", true),
                    _createCommentVNode(" 用户身份胶囊 / 离线访客胶囊 "),
                    (currentUser.isGuest)
                      ? (_openBlock(), _createElementBlock("div", _hoisted_52, [...(_cache[26] || (_cache[26] = [
                          _createElementVNode("span", { class: "w-1.5 h-1.5 rounded-full bg-emerald-400 animate-pulse" }, null, -1 /* CACHED */),
                          _createElementVNode("span", { class: "font-semibold text-emerald-300 text-xs" }, "访客", -1 /* CACHED */)
                        ]))]))
                      : (_openBlock(), _createElementBlock("button", {
                          key: 2,
                          onClick: openPwdModal,
                          class: "flex items-center gap-1 sm:gap-1.5 px-2 sm:px-2.5 py-1 sm:py-1.5 bg-slate-950 hover:bg-slate-900 border border-slate-800 hover:border-slate-700 rounded-xl text-xs whitespace-nowrap shrink-0 transition-all cursor-pointer",
                          title: "点击修改当前账户密码"
                        }, [
                          _createElementVNode("span", {
                            class: _normalizeClass(["w-2 h-2 rounded-full", currentUser.role === 'admin' ? 'bg-amber-400' : 'bg-cyan-400'])
                          }, null, 2 /* CLASS */),
                          _createElementVNode("span", _hoisted_54, _toDisplayString(currentUser.username), 1 /* TEXT */)
                        ], 8 /* PROPS */, _hoisted_53)),
                    _createCommentVNode(" 放弃修改按钮 (仅在有未保存修改时展示) "),
                    isDirty
                      ? (_openBlock(), _createElementBlock("button", {
                          key: 3,
                          onClick: discardUnsavedChanges,
                          class: "text-slate-400 hover:text-rose-400 bg-slate-800/80 hover:bg-slate-800 border border-slate-700/60 font-medium px-2 sm:px-3 py-1 sm:py-2 rounded-xl text-xs flex items-center gap-1 transition-all whitespace-nowrap shrink-0 cursor-pointer",
                          title: "放弃当前未保存的修改，恢复到上一次保存的设置"
                        }, [...(_cache[27] || (_cache[27] = [
                          _createElementVNode("svg", {
                            class: "w-3.5 h-3.5",
                            fill: "none",
                            stroke: "currentColor",
                            viewBox: "0 0 24 24"
                          }, [
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M3 10h10a5 5 0 015 5v2m0 0l-4-4m4 4l4-4M3 10l4-4m-4 4l4 4"
                            })
                          ], -1 /* CACHED */),
                          _createElementVNode("span", { class: "hidden sm:inline" }, "放弃", -1 /* CACHED */)
                        ]))], 8 /* PROPS */, _hoisted_55))
                      : _createCommentVNode("v-if", true),
                    _createCommentVNode(" 保存并发布按钮 "),
                    _createElementVNode("button", {
                      onClick: $event => (saveConfig()),
                      disabled: saving,
                      class: "relative bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 disabled:opacity-60 text-white font-semibold p-2 sm:px-4 sm:py-2 rounded-xl text-xs flex items-center gap-1.5 shadow-lg shadow-cyan-500/20 transition-all whitespace-nowrap shrink-0 cursor-pointer",
                      title: saving ? '正在保存配置' : (currentUser.isGuest ? '保存本地配置' : '保存并发布配置'),
                      "aria-label": saving ? '正在保存配置' : (currentUser.isGuest ? '保存本地配置' : '保存并发布配置')
                    }, [
                      isDirty
                        ? (_openBlock(), _createElementBlock("span", _hoisted_57))
                        : _createCommentVNode("v-if", true),
                      isDirty
                        ? (_openBlock(), _createElementBlock("span", _hoisted_58))
                        : _createCommentVNode("v-if", true),
                      _cache[28] || (_cache[28] = _createElementVNode("svg", {
                        class: "w-3.5 h-3.5",
                        fill: "none",
                        stroke: "currentColor",
                        viewBox: "0 0 24 24"
                      }, [
                        _createElementVNode("path", {
                          "stroke-linecap": "round",
                          "stroke-linejoin": "round",
                          "stroke-width": "2",
                          d: "M8 7H5a2 2 0 00-2 2v9a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-3m-1 4l-3 3m0 0l-3-3m3 3V4"
                        })
                      ], -1 /* CACHED */)),
                      _createElementVNode("span", _hoisted_59, _toDisplayString(saving ? '保存中' : (currentUser.isGuest ? '保存' : '保存发布')), 1 /* TEXT */)
                    ], 8 /* PROPS */, _hoisted_56),
                    _createCommentVNode(" 退出登录 / 退出浏览器本地工作台 "),
                    _createElementVNode("button", {
                      onClick: logout,
                      class: "text-slate-400 hover:text-rose-400 p-1.5 sm:p-2 rounded-xl hover:bg-slate-800 transition-colors cursor-pointer shrink-0",
                      title: currentUser.isGuest ? '退出浏览器本地工作台' : '退出登录'
                    }, [...(_cache[29] || (_cache[29] = [
                      _createElementVNode("svg", {
                        class: "w-4 h-4",
                        fill: "none",
                        stroke: "currentColor",
                        viewBox: "0 0 24 24"
                      }, [
                        _createElementVNode("path", {
                          "stroke-linecap": "round",
                          "stroke-linejoin": "round",
                          "stroke-width": "2",
                          d: "M17 16l4-4m0 0l-4-4m4 4H7m6 4v1a3 3 0 01-3 3H6a3 3 0 01-3-3V7a3 3 0 013-3h4a3 3 0 013 3v1"
                        })
                      ], -1 /* CACHED */)
                    ]))], 8 /* PROPS */, _hoisted_60)
                  ])
                ]),
                _createCommentVNode(" 独立导航网格，避免菜单与品牌、账号操作相互挤压 "),
                _createElementVNode("nav", _hoisted_61, [
                  _createElementVNode("div", _hoisted_62, [
                    _createElementVNode("button", {
                      onClick: $event => (activeTab = 'subs'),
                      class: _normalizeClass([activeTab === 'subs' ? 'bg-cyan-500/20 text-cyan-300 font-bold border border-cyan-500/40 shadow-sm' : 'text-slate-400 bg-slate-900 border border-slate-800/80', "top-nav-item px-1 lg:px-2 py-1 rounded-lg text-[11px] lg:text-xs whitespace-nowrap transition-all flex items-center gap-1 cursor-pointer"])
                    }, [
                      _cache[30] || (_cache[30] = _createElementVNode("span", {
                        class: "sm:hidden lg:inline",
                        "aria-hidden": "true"
                      }, "🛰️", -1 /* CACHED */)),
                      _cache[31] || (_cache[31] = _createElementVNode("span", null, "订阅聚合", -1 /* CACHED */)),
                      ((config.subscriptions || []).length > 0)
                        ? (_openBlock(), _createElementBlock("span", _hoisted_64, [
                            _createTextVNode(_toDisplayString((config.subscriptions || []).filter(s => s.enabled !== false).length), 1 /* TEXT */),
                            ((config.subscriptions || []).filter(s => s.enabled === false).length > 0)
                              ? (_openBlock(), _createElementBlock("span", _hoisted_65, "/" + _toDisplayString((config.subscriptions || []).length), 1 /* TEXT */))
                              : _createCommentVNode("v-if", true)
                          ]))
                        : _createCommentVNode("v-if", true)
                    ], 10 /* CLASS, PROPS */, _hoisted_63),
                    _createElementVNode("button", {
                      onClick: $event => (activeTab = 'converter'),
                      class: _normalizeClass([activeTab === 'converter' ? 'bg-cyan-500/20 text-cyan-300 font-bold border border-cyan-500/40 shadow-sm' : 'text-slate-400 bg-slate-900 border border-slate-800/80', "top-nav-item px-1 lg:px-2 py-1 rounded-lg text-[11px] lg:text-xs whitespace-nowrap transition-all flex items-center gap-1 cursor-pointer"])
                    }, [...(_cache[32] || (_cache[32] = [
                      _createElementVNode("span", {
                        class: "sm:hidden lg:inline",
                        "aria-hidden": "true"
                      }, "🔄", -1 /* CACHED */),
                      _createElementVNode("span", null, "订阅转换", -1 /* CACHED */)
                    ]))], 10 /* CLASS, PROPS */, _hoisted_66),
                    _createElementVNode("button", {
                      onClick: $event => (activeTab = 'gui'),
                      class: _normalizeClass([activeTab === 'gui' ? 'bg-cyan-500/20 text-cyan-300 font-bold border border-cyan-500/40 shadow-sm' : 'text-slate-400 bg-slate-900 border border-slate-800/80', "top-nav-item px-1 lg:px-2 py-1 rounded-lg text-[11px] lg:text-xs whitespace-nowrap transition-all flex items-center gap-1 cursor-pointer"])
                    }, [...(_cache[33] || (_cache[33] = [
                      _createElementVNode("span", {
                        class: "sm:hidden lg:inline",
                        "aria-hidden": "true"
                      }, "🎨", -1 /* CACHED */),
                      _createElementVNode("span", null, "规则分流", -1 /* CACHED */)
                    ]))], 10 /* CLASS, PROPS */, _hoisted_67),
                    _createElementVNode("button", {
                      onClick: $event => (activeTab = 'editor'),
                      class: _normalizeClass([activeTab === 'editor' ? 'bg-cyan-500/20 text-cyan-300 font-bold border border-cyan-500/40 shadow-sm' : 'text-slate-400 bg-slate-900 border border-slate-800/80', "top-nav-item px-1 lg:px-2 py-1 rounded-lg text-[11px] lg:text-xs whitespace-nowrap transition-all flex items-center gap-1 cursor-pointer"])
                    }, [...(_cache[34] || (_cache[34] = [
                      _createElementVNode("span", {
                        class: "sm:hidden lg:inline",
                        "aria-hidden": "true"
                      }, "💻", -1 /* CACHED */),
                      _createElementVNode("span", null, "JS 脚本", -1 /* CACHED */)
                    ]))], 10 /* CLASS, PROPS */, _hoisted_68),
                    _createElementVNode("button", {
                      onClick: $event => (activeTab = 'clients'),
                      class: _normalizeClass([activeTab === 'clients' ? 'bg-cyan-500/20 text-cyan-300 font-bold border border-cyan-500/40 shadow-sm' : 'text-slate-400 bg-slate-900 border border-slate-800/80', "top-nav-item px-1 lg:px-2 py-1 rounded-lg text-[11px] lg:text-xs whitespace-nowrap transition-all flex items-center gap-1 cursor-pointer"])
                    }, [...(_cache[35] || (_cache[35] = [
                      _createElementVNode("span", {
                        class: "sm:hidden lg:inline",
                        "aria-hidden": "true"
                      }, "📱", -1 /* CACHED */),
                      _createElementVNode("span", null, "客户端接入", -1 /* CACHED */)
                    ]))], 10 /* CLASS, PROPS */, _hoisted_69),
                    _createElementVNode("button", {
                      onClick: $event => (activeTab = 'logs'),
                      class: _normalizeClass([activeTab === 'logs' ? 'bg-cyan-500/20 text-cyan-300 font-bold border border-cyan-500/40 shadow-sm' : 'text-slate-400 bg-slate-900 border border-slate-800/80', "top-nav-item px-1 lg:px-2 py-1 rounded-lg text-[11px] lg:text-xs whitespace-nowrap transition-all flex items-center gap-1 cursor-pointer"])
                    }, [...(_cache[36] || (_cache[36] = [
                      _createElementVNode("span", {
                        class: "sm:hidden lg:inline",
                        "aria-hidden": "true"
                      }, "📋", -1 /* CACHED */),
                      _createElementVNode("span", null, "日志", -1 /* CACHED */)
                    ]))], 10 /* CLASS, PROPS */, _hoisted_70),
                    _createElementVNode("button", {
                      onClick: $event => (activeTab = 'settings'),
                      class: _normalizeClass([activeTab === 'settings' ? 'bg-amber-500/20 text-amber-300 font-bold border border-amber-500/40 shadow-sm' : 'text-slate-400 bg-slate-900 border border-slate-800/80', "top-nav-item px-1 lg:px-2 py-1 rounded-lg text-[11px] lg:text-xs whitespace-nowrap transition-all flex items-center gap-1 cursor-pointer"])
                    }, [...(_cache[37] || (_cache[37] = [
                      _createElementVNode("span", {
                        class: "sm:hidden lg:inline",
                        "aria-hidden": "true"
                      }, "⚙️", -1 /* CACHED */),
                      _createElementVNode("span", null, "设置", -1 /* CACHED */)
                    ]))], 10 /* CLASS, PROPS */, _hoisted_71)
                  ])
                ])
              ]),
              _createCommentVNode(" 内容主体 "),
              _createElementVNode("main", _hoisted_72, [
                _createCommentVNode(" ========================================== "),
                _createCommentVNode(" Tab 0: 🛰️ 订阅聚合 & 3X-UI 流量看板 "),
                _createCommentVNode(" ========================================== "),
                _withDirectives(_createElementVNode("div", _hoisted_73, [
                  _createCommentVNode(" 云端托管模式：专属全格式聚合直链 Banner "),
                  (storageMode === 'cloud' && !currentUser.isGuest)
                    ? (_openBlock(), _createElementBlock("div", _hoisted_74, [
                        _createCommentVNode(" 标题与状态行 "),
                        _createElementVNode("div", _hoisted_75, [
                          _cache[38] || (_cache[38] = _createStaticVNode("<div class=\"flex items-center gap-2.5\"><div class=\"w-8 h-8 rounded-xl bg-cyan-500/10 border border-cyan-500/20 flex items-center justify-center text-cyan-400 shrink-0\"><svg class=\"w-4 h-4\" fill=\"none\" stroke=\"currentColor\" viewBox=\"0 0 24 24\"><path stroke-linecap=\"round\" stroke-linejoin=\"round\" stroke-width=\"2\" d=\"M13.828 10.172a4 4 0 00-5.656 0l-4 4a4 4 0 105.656 5.656l1.102-1.101m-.758-4.899a4 4 0 005.656 0l4-4a4 4 0 00-5.656-5.656l-1.1 1.1\"></path></svg></div><div><span class=\"text-xs font-bold text-white\">专属全格式聚合直链 (Multi-Format SubHub)</span><span class=\"text-[11px] text-slate-400 ml-1.5 hidden sm:inline\">自动识别客户端类型与协议</span></div></div>", 1)),
                          _createCommentVNode(" 有效期状态标签 "),
                          _createElementVNode("div", _hoisted_76, [
                            isTokenExpired
                              ? (_openBlock(), _createElementBlock("span", _hoisted_77, " ⚠️ 订阅已过期 "))
                              : (config.tokenExpiresAt)
                                ? (_openBlock(), _createElementBlock("span", _hoisted_78, " ⏳ 到期: " + _toDisplayString(formatDate(config.tokenExpiresAt)), 1 /* TEXT */))
                                : (_openBlock(), _createElementBlock("span", _hoisted_79, " ✨ 永久有效 "))
                          ])
                        ]),
                        _createCommentVNode(" 主推：🤖 智能自适应订阅直链 (高亮卡片) "),
                        _createElementVNode("div", _hoisted_80, [
                          _createElementVNode("div", _hoisted_81, [
                            _cache[39] || (_cache[39] = _createElementVNode("div", { class: "flex items-center gap-1.5 text-xs text-cyan-300 font-bold" }, [
                              _createElementVNode("span", null, "🤖 智能自适应订阅直链"),
                              _createElementVNode("span", { class: "text-[10px] bg-cyan-500/20 text-cyan-200 px-1.5 py-0.2 rounded border border-cyan-400/30 font-normal" }, "全客户端通用 · 自动适配格式")
                            ], -1 /* CACHED */)),
                            _createElementVNode("div", _hoisted_82, _toDisplayString(smartSubUrl), 1 /* TEXT */)
                          ]),
                          _createElementVNode("button", {
                            onClick: copySmartSubUrl,
                            class: "px-4 py-2 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white rounded-xl text-xs font-semibold shrink-0 shadow-lg shadow-cyan-500/20 transition-all flex items-center justify-center gap-1.5 cursor-pointer"
                          }, [...(_cache[40] || (_cache[40] = [
                            _createElementVNode("svg", {
                              class: "w-3.5 h-3.5",
                              fill: "none",
                              stroke: "currentColor",
                              viewBox: "0 0 24 24"
                            }, [
                              _createElementVNode("path", {
                                "stroke-linecap": "round",
                                "stroke-linejoin": "round",
                                "stroke-width": "2",
                                d: "M8 5H6a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2v-1M8 5a2 2 0 002 2h2a2 2 0 002-2M8 5a2 2 0 012-2h2a2 2 0 012 2m0 0h2a2 2 0 012 2v3m2 4H10m0 0l3-3m-3 3l3 3"
                              })
                            ], -1 /* CACHED */),
                            _createElementVNode("span", null, "复制通用直链", -1 /* CACHED */)
                          ]))], 8 /* PROPS */, _hoisted_83)
                        ]),
                        _createCommentVNode(" 折叠/展开独立客户端格式链接 "),
                        _createElementVNode("div", _hoisted_84, [
                          _createElementVNode("button", {
                            type: "button",
                            onClick: $event => (showExtraSubFormats = !showExtraSubFormats),
                            class: "w-full py-1.5 px-3 bg-slate-950/60 hover:bg-slate-950 text-slate-400 hover:text-slate-200 border border-slate-800/80 rounded-xl text-xs flex items-center justify-between transition-colors cursor-pointer"
                          }, [
                            _cache[41] || (_cache[41] = _createElementVNode("span", { class: "flex items-center gap-1.5" }, [
                              _createElementVNode("span", null, "⚙️ 独立格式订阅直链 (Clash / Base64 / Sing-Box / Surge)")
                            ], -1 /* CACHED */)),
                            _createElementVNode("span", _hoisted_86, [
                              _createElementVNode("span", null, _toDisplayString(showExtraSubFormats ? '点击收起 ▴' : '点击展开 ▾'), 1 /* TEXT */)
                            ])
                          ], 8 /* PROPS */, _hoisted_85),
                          _createCommentVNode(" 各专用客户端格式栅格 (4列) "),
                          _withDirectives(_createElementVNode("div", _hoisted_87, [
                            _createCommentVNode(" 1. Clash / Mihomo YAML "),
                            _createElementVNode("div", _hoisted_88, [
                              _createElementVNode("div", _hoisted_89, [
                                _cache[42] || (_cache[42] = _createElementVNode("div", { class: "text-[10px] text-cyan-400 font-bold uppercase tracking-wide" }, "🌟 Clash / Mihomo (YAML)", -1 /* CACHED */)),
                                _createElementVNode("div", _hoisted_90, _toDisplayString(clashYamlUrl), 1 /* TEXT */)
                              ]),
                              _createElementVNode("button", {
                                onClick: copyClashUrl,
                                class: "w-full py-1 bg-cyan-500/10 hover:bg-cyan-500/20 text-cyan-300 border border-cyan-500/20 rounded-lg text-xs font-medium transition-colors cursor-pointer text-center"
                              }, " 复制 Clash 订阅 ", 8 /* PROPS */, _hoisted_91)
                            ]),
                            _createCommentVNode(" 2. Shadowrocket / V2Ray Base64 "),
                            _createElementVNode("div", _hoisted_92, [
                              _createElementVNode("div", _hoisted_93, [
                                _cache[43] || (_cache[43] = _createElementVNode("div", { class: "text-[10px] text-emerald-400 font-bold uppercase tracking-wide" }, "🔗 小火箭 / V2Ray (Base64)", -1 /* CACHED */)),
                                _createElementVNode("div", _hoisted_94, _toDisplayString(base64Url), 1 /* TEXT */)
                              ]),
                              _createElementVNode("button", {
                                onClick: copyBase64Url,
                                class: "w-full py-1 bg-emerald-500/10 hover:bg-emerald-500/20 text-emerald-300 border border-emerald-500/20 rounded-lg text-xs font-medium transition-colors cursor-pointer text-center"
                              }, " 复制 Base64 订阅 ", 8 /* PROPS */, _hoisted_95)
                            ]),
                            _createCommentVNode(" 3. Sing-Box JSON "),
                            _createElementVNode("div", _hoisted_96, [
                              _createElementVNode("div", _hoisted_97, [
                                _cache[44] || (_cache[44] = _createElementVNode("div", { class: "text-[10px] text-amber-400 font-bold uppercase tracking-wide" }, "📦 Sing-Box (JSON)", -1 /* CACHED */)),
                                _createElementVNode("div", _hoisted_98, _toDisplayString(singBoxUrl), 1 /* TEXT */)
                              ]),
                              _createElementVNode("button", {
                                onClick: copySingBoxUrl,
                                class: "w-full py-1 bg-amber-500/10 hover:bg-amber-500/20 text-amber-300 border border-amber-500/20 rounded-lg text-xs font-medium transition-colors cursor-pointer text-center"
                              }, " 复制 Sing-Box 配置 ", 8 /* PROPS */, _hoisted_99)
                            ]),
                            _createCommentVNode(" 4. Surge Proxy List "),
                            _createElementVNode("div", _hoisted_100, [
                              _createElementVNode("div", _hoisted_101, [
                                _cache[45] || (_cache[45] = _createElementVNode("div", { class: "text-[10px] text-rose-400 font-bold uppercase tracking-wide" }, "⚡ Surge (Proxy List)", -1 /* CACHED */)),
                                _createElementVNode("div", _hoisted_102, _toDisplayString(surgeUrl), 1 /* TEXT */)
                              ]),
                              _createElementVNode("button", {
                                onClick: copySurgeUrl,
                                class: "w-full py-1 bg-rose-500/10 hover:bg-rose-500/20 text-rose-300 border border-rose-500/20 rounded-lg text-xs font-medium transition-colors cursor-pointer text-center"
                              }, " 复制 Surge 列表 ", 8 /* PROPS */, _hoisted_103)
                            ])
                          ], 512 /* NEED_PATCH */), [
                            [_vShow, showExtraSubFormats]
                          ])
                        ])
                      ]))
                    : (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
                        _createCommentVNode(" 浏览器本地模式：即时生成与配置下载 Banner "),
                        _createElementVNode("div", _hoisted_104, [
                          _createElementVNode("div", _hoisted_105, [
                            _cache[47] || (_cache[47] = _createStaticVNode("<div class=\"flex items-center gap-2.5\"><div class=\"w-8 h-8 rounded-xl bg-emerald-500/10 border border-emerald-500/30 flex items-center justify-center text-emerald-400 shrink-0 text-base font-bold\"> 🛡️ </div><div><div class=\"flex items-center gap-2\"><span class=\"text-xs font-bold text-white\">浏览器本地工作台</span><span class=\"text-[10px] bg-emerald-500/20 text-emerald-300 px-2 py-0.2 rounded-full border border-emerald-500/30 font-mono\">本地持久化 · 服务端不落盘</span></div><p class=\"text-[11px] text-slate-400 mt-0.5\">配置仅持久化在当前浏览器；生成时会临时提交给当前 SubHub 服务处理，但不会写入账号配置。点击下方按钮即可生成并下载：</p></div></div>", 1)),
                            _createElementVNode("div", _hoisted_106, [
                              (currentUser.isGuest && systemSettings.allowRegistration)
                                ? (_openBlock(), _createElementBlock("button", {
                                    key: 0,
                                    onClick: $event => (showPromoteModal = true),
                                    class: "px-3 py-1.5 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white rounded-xl text-xs font-semibold shadow-md shadow-cyan-500/20 transition-all cursor-pointer flex items-center gap-1"
                                  }, [...(_cache[46] || (_cache[46] = [
                                    _createElementVNode("span", null, "☁️ 注册账号并启用订阅直链", -1 /* CACHED */)
                                  ]))], 8 /* PROPS */, _hoisted_107))
                                : _createCommentVNode("v-if", true)
                            ])
                          ]),
                          _createCommentVNode(" 本地快速下载配置栏 (5个按钮) "),
                          _createElementVNode("div", _hoisted_108, [
                            _createElementVNode("button", {
                              onClick: $event => (downloadLocalCompiled('clash')),
                              disabled: !!compilingLocalTarget,
                              class: "bg-slate-950 hover:bg-slate-800 border border-cyan-500/30 hover:border-cyan-500/60 p-2.5 rounded-xl text-left cursor-pointer transition-all space-y-0.5"
                            }, [
                              _createElementVNode("div", _hoisted_110, [
                                _cache[48] || (_cache[48] = _createElementVNode("span", null, "🌟 Clash YAML", -1 /* CACHED */)),
                                (compilingLocalTarget === 'clash')
                                  ? (_openBlock(), _createElementBlock("span", _hoisted_111, "⏳"))
                                  : _createCommentVNode("v-if", true)
                              ]),
                              _cache[49] || (_cache[49] = _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "下载 .yaml 配置", -1 /* CACHED */))
                            ], 8 /* PROPS */, _hoisted_109),
                            _createElementVNode("button", {
                              onClick: $event => (downloadLocalCompiled('singbox')),
                              disabled: !!compilingLocalTarget,
                              class: "bg-slate-950 hover:bg-slate-800 border border-amber-500/30 hover:border-amber-500/60 p-2.5 rounded-xl text-left cursor-pointer transition-all space-y-0.5"
                            }, [
                              _createElementVNode("div", _hoisted_113, [
                                _cache[50] || (_cache[50] = _createElementVNode("span", null, "📦 Sing-Box JSON", -1 /* CACHED */)),
                                (compilingLocalTarget === 'singbox')
                                  ? (_openBlock(), _createElementBlock("span", _hoisted_114, "⏳"))
                                  : _createCommentVNode("v-if", true)
                              ]),
                              _cache[51] || (_cache[51] = _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "下载 .json 配置", -1 /* CACHED */))
                            ], 8 /* PROPS */, _hoisted_112),
                            _createElementVNode("button", {
                              onClick: $event => (downloadLocalCompiled('surge')),
                              disabled: !!compilingLocalTarget,
                              class: "bg-slate-950 hover:bg-slate-800 border border-rose-500/30 hover:border-rose-500/60 p-2.5 rounded-xl text-left cursor-pointer transition-all space-y-0.5"
                            }, [
                              _createElementVNode("div", _hoisted_116, [
                                _cache[52] || (_cache[52] = _createElementVNode("span", null, "⚡ Surge Rules", -1 /* CACHED */)),
                                (compilingLocalTarget === 'surge')
                                  ? (_openBlock(), _createElementBlock("span", _hoisted_117, "⏳"))
                                  : _createCommentVNode("v-if", true)
                              ]),
                              _cache[53] || (_cache[53] = _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "下载 .conf 规则", -1 /* CACHED */))
                            ], 8 /* PROPS */, _hoisted_115),
                            _createElementVNode("button", {
                              onClick: $event => (downloadLocalCompiled('base64')),
                              disabled: !!compilingLocalTarget,
                              class: "bg-slate-950 hover:bg-slate-800 border border-emerald-500/30 hover:border-emerald-500/60 p-2.5 rounded-xl text-left cursor-pointer transition-all space-y-0.5"
                            }, [
                              _createElementVNode("div", _hoisted_119, [
                                _cache[54] || (_cache[54] = _createElementVNode("span", null, "🍎 Base64 节点", -1 /* CACHED */)),
                                (compilingLocalTarget === 'base64')
                                  ? (_openBlock(), _createElementBlock("span", _hoisted_120, "⏳"))
                                  : _createCommentVNode("v-if", true)
                              ]),
                              _cache[55] || (_cache[55] = _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "下载 .txt 节点", -1 /* CACHED */))
                            ], 8 /* PROPS */, _hoisted_118),
                            _createElementVNode("button", {
                              onClick: $event => (downloadLocalCompiled('js')),
                              disabled: !!compilingLocalTarget,
                              class: "bg-slate-950 hover:bg-slate-800 border border-purple-500/30 hover:border-purple-500/60 p-2.5 rounded-xl text-left cursor-pointer transition-all space-y-0.5 col-span-2 sm:col-span-1"
                            }, [
                              _createElementVNode("div", _hoisted_122, [
                                _cache[56] || (_cache[56] = _createElementVNode("span", null, "💻 JS 覆写脚本", -1 /* CACHED */)),
                                (compilingLocalTarget === 'js')
                                  ? (_openBlock(), _createElementBlock("span", _hoisted_123, "⏳"))
                                  : _createCommentVNode("v-if", true)
                              ]),
                              _cache[57] || (_cache[57] = _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "下载 .js 脚本", -1 /* CACHED */))
                            ], 8 /* PROPS */, _hoisted_121)
                          ])
                        ])
                      ], 2112 /* STABLE_FRAGMENT, DEV_ROOT_FRAGMENT */)),
                  _createCommentVNode(" 聚合总流量看板 "),
                  _createElementVNode("div", _hoisted_124, [
                    _createElementVNode("div", _hoisted_125, [
                      _cache[60] || (_cache[60] = _createStaticVNode("<div class=\"flex items-center gap-3\"><div class=\"w-10 h-10 rounded-2xl bg-cyan-500/10 border border-cyan-500/30 flex items-center justify-center text-cyan-400\"><svg class=\"w-5 h-5\" fill=\"none\" stroke=\"currentColor\" viewBox=\"0 0 24 24\"><path stroke-linecap=\"round\" stroke-linejoin=\"round\" stroke-width=\"2\" d=\"M9 19v-6a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2a2 2 0 002-2zm0 0V9a2 2 0 012-2h2a2 2 0 012 2v10m-6 0a2 2 0 002 2h2a2 2 0 002-2m0 0V5a2 2 0 012-2h2a2 2 0 012 2v14a2 2 0 01-2 2h-2a2 2 0 01-2-2z\"></path></svg></div><div><h2 class=\"text-base font-bold text-white flex items-center gap-2\"><span>多订阅聚合流量总览</span><span class=\"text-[10px] bg-cyan-500/10 text-cyan-400 px-2 py-0.5 rounded-full border border-cyan-500/20 font-mono\">Live Quota</span></h2><p class=\"text-xs text-slate-400\">实时解析上游 Subscription-Userinfo 响应头，汇总所有节点的已用量与剩余时间</p></div></div>", 1)),
                      _createElementVNode("div", _hoisted_126, [
                        (!currentUser.isGuest)
                          ? (_openBlock(), _createElementBlock("button", {
                              key: 0,
                              onClick: refreshAllSubs,
                              disabled: refreshingSubs,
                              class: "flex-1 md:flex-initial bg-slate-800 hover:bg-slate-700 disabled:opacity-60 text-cyan-400 border border-slate-700 text-xs px-4 py-2.5 rounded-xl font-medium flex items-center justify-center gap-1.5 transition-all shadow-sm cursor-pointer"
                            }, [
                              (_openBlock(), _createElementBlock("svg", {
                                class: _normalizeClass(["w-3.5 h-3.5", refreshingSubs ? 'animate-spin' : '']),
                                fill: "none",
                                stroke: "currentColor",
                                viewBox: "0 0 24 24"
                              }, [...(_cache[58] || (_cache[58] = [
                                _createElementVNode("path", {
                                  "stroke-linecap": "round",
                                  "stroke-linejoin": "round",
                                  "stroke-width": "2",
                                  d: "M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"
                                }, null, -1 /* CACHED */)
                              ]))], 2 /* CLASS */)),
                              _createElementVNode("span", null, _toDisplayString(refreshingSubs ? '正在同步上游...' : '一键同步刷新'), 1 /* TEXT */)
                            ], 8 /* PROPS */, _hoisted_127))
                          : _createCommentVNode("v-if", true),
                        _createElementVNode("button", {
                          onClick: openAddSubModal,
                          class: "flex-1 md:flex-initial bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white text-xs px-4 py-2.5 rounded-xl font-semibold flex items-center justify-center gap-1.5 shadow-lg shadow-cyan-500/20 transition-all cursor-pointer"
                        }, [...(_cache[59] || (_cache[59] = [
                          _createElementVNode("svg", {
                            class: "w-3.5 h-3.5",
                            fill: "none",
                            stroke: "currentColor",
                            viewBox: "0 0 24 24"
                          }, [
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M12 4v16m8-8H4"
                            })
                          ], -1 /* CACHED */),
                          _createElementVNode("span", null, "添加订阅源", -1 /* CACHED */)
                        ]))], 8 /* PROPS */, _hoisted_128)
                      ])
                    ]),
                    _createCommentVNode(" 统计指标网格 "),
                    _createElementVNode("div", _hoisted_129, [
                      _createElementVNode("div", _hoisted_130, [
                        _cache[61] || (_cache[61] = _createElementVNode("span", { class: "text-xs text-slate-400 font-medium" }, "总计已用流量", -1 /* CACHED */)),
                        _createElementVNode("div", _hoisted_131, _toDisplayString(formatBytes(totalTrafficStats.used)), 1 /* TEXT */),
                        _createElementVNode("span", _hoisted_132, " 📤 上传: " + _toDisplayString(formatBytes(totalTrafficStats.upload)) + " | 📥 下载: " + _toDisplayString(formatBytes(totalTrafficStats.download)), 1 /* TEXT */)
                      ]),
                      _createElementVNode("div", _hoisted_133, [
                        _cache[62] || (_cache[62] = _createElementVNode("span", { class: "text-xs text-slate-400 font-medium" }, "订阅总配额 / 剩余", -1 /* CACHED */)),
                        _createElementVNode("div", _hoisted_134, _toDisplayString(totalTrafficStats.total > 0 ? formatBytes(totalTrafficStats.remaining) : '无上限 / 未提供'), 1 /* TEXT */),
                        _createElementVNode("span", _hoisted_135, " 总额: " + _toDisplayString(totalTrafficStats.total > 0 ? formatBytes(totalTrafficStats.total) : '根据机场规则'), 1 /* TEXT */)
                      ]),
                      _createElementVNode("div", _hoisted_136, [
                        _cache[63] || (_cache[63] = _createElementVNode("span", { class: "text-xs text-slate-400 font-medium" }, "账户最早到期日", -1 /* CACHED */)),
                        _createElementVNode("div", {
                          class: _normalizeClass(["text-xl font-extrabold mt-1 font-mono", totalTrafficStats.earliestExpire ? 'text-amber-400' : 'text-emerald-400'])
                        }, _toDisplayString(totalTrafficStats.earliestExpire ? calcDaysLeft(totalTrafficStats.earliestExpire) : '永久有效'), 3 /* TEXT, CLASS */),
                        _createElementVNode("span", _hoisted_137, _toDisplayString(totalTrafficStats.earliestExpire ? formatDate(new Date(totalTrafficStats.earliestExpire).toISOString()) : '所有订阅均无过期限制'), 1 /* TEXT */)
                      ]),
                      _createElementVNode("div", _hoisted_138, [
                        _cache[65] || (_cache[65] = _createElementVNode("span", { class: "text-xs text-slate-400 font-medium" }, "已聚合节点总数", -1 /* CACHED */)),
                        _createElementVNode("div", _hoisted_139, [
                          _createTextVNode(_toDisplayString(totalTrafficStats.totalNodes) + " ", 1 /* TEXT */),
                          _cache[64] || (_cache[64] = _createElementVNode("span", { class: "text-xs font-normal text-slate-400" }, "个节点", -1 /* CACHED */))
                        ]),
                        _createElementVNode("span", _hoisted_140, " 来自 " + _toDisplayString((config.subscriptions || []).filter(s => s.enabled !== false).length) + " 个活跃订阅源 ", 1 /* TEXT */)
                      ])
                    ]),
                    _createCommentVNode(" 聚合进度条 "),
                    (totalTrafficStats.total > 0)
                      ? (_openBlock(), _createElementBlock("div", _hoisted_141, [
                          _createElementVNode("div", _hoisted_142, [
                            _cache[66] || (_cache[66] = _createElementVNode("span", { class: "text-slate-300" }, "总流量使用率", -1 /* CACHED */)),
                            _createElementVNode("span", _hoisted_143, _toDisplayString(totalTrafficStats.percentUsed) + "%", 1 /* TEXT */)
                          ]),
                          _createElementVNode("div", _hoisted_144, [
                            _createElementVNode("div", {
                              class: "h-full rounded-full transition-all duration-500 bg-gradient-to-r from-cyan-500 via-blue-500 to-indigo-500 shadow-lg shadow-cyan-500/30",
                              style: _normalizeStyle({ width: `${totalTrafficStats.percentUsed}%` })
                            }, null, 4 /* STYLE */)
                          ])
                        ]))
                      : _createCommentVNode("v-if", true)
                  ]),
                  _createCommentVNode(" 订阅源列表 "),
                  _createElementVNode("div", _hoisted_145, [
                    _createElementVNode("div", _hoisted_146, [
                      _createElementVNode("h3", _hoisted_147, [
                        _cache[67] || (_cache[67] = _createElementVNode("span", null, "📡 已配置的上游订阅源列表", -1 /* CACHED */)),
                        _createElementVNode("span", _hoisted_148, "(" + _toDisplayString((config.subscriptions || []).length) + " 个)", 1 /* TEXT */)
                      ])
                    ]),
                    _createCommentVNode(" 空状态提示 "),
                    (!config.subscriptions || config.subscriptions.length === 0)
                      ? (_openBlock(), _createElementBlock("div", _hoisted_149, [
                          _cache[69] || (_cache[69] = _createElementVNode("div", { class: "w-14 h-14 bg-slate-800/80 rounded-2xl flex items-center justify-center text-slate-400 mx-auto text-2xl" }, " 🛰️ ", -1 /* CACHED */)),
                          _cache[70] || (_cache[70] = _createElementVNode("h4", { class: "text-sm font-bold text-white" }, "暂未添加任何上游订阅", -1 /* CACHED */)),
                          _cache[71] || (_cache[71] = _createElementVNode("p", { class: "text-xs text-slate-400 max-w-md mx-auto leading-relaxed" }, " 你可以添加你的自建 VPS 节点、订阅链接或各大机场订阅。系统将自动识别来源类型，聚合全部节点并汇总流量与到期时间！ ", -1 /* CACHED */)),
                          _createElementVNode("button", {
                            onClick: openAddSubModal,
                            class: "mt-2 inline-flex items-center gap-1.5 bg-gradient-to-r from-cyan-500 to-blue-600 text-white font-semibold text-xs px-5 py-2.5 rounded-xl shadow-lg shadow-cyan-500/20 cursor-pointer"
                          }, [...(_cache[68] || (_cache[68] = [
                            _createElementVNode("span", null, "➕ 立即添加第一个订阅源", -1 /* CACHED */)
                          ]))], 8 /* PROPS */, _hoisted_150)
                        ]))
                      : (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
                          _createCommentVNode(" 订阅卡片网格 "),
                          _createElementVNode("div", _hoisted_151, [
                            (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(sortedSubscriptions, (sub) => {
                              return (_openBlock(), _createElementBlock("div", {
                                key: sub.id,
                                class: _normalizeClass([sub.enabled !== false ? 'border-slate-800 bg-slate-900 shadow-xl' : 'border-slate-800/60 bg-slate-950/70 opacity-65 grayscale-[25%] shadow-none', "border rounded-2xl p-5 flex flex-col justify-between gap-3.5 transition-all"])
                              }, [
                                _createCommentVNode(" 卡片头部 (严格单行不换行，标题超长自动省略) "),
                                _createElementVNode("div", null, [
                                  _createElementVNode("div", _hoisted_152, [
                                    _createElementVNode("div", _hoisted_153, [
                                      _createElementVNode("span", {
                                        class: "text-sm font-bold text-white truncate max-w-[130px] sm:max-w-[190px]",
                                        title: sub.name
                                      }, _toDisplayString(sub.name), 9 /* TEXT, PROPS */, _hoisted_154),
                                      _createCommentVNode(" 自动识别的来源平台徽章 "),
                                      (sub.sourceType)
                                        ? (_openBlock(), _createElementBlock("span", _hoisted_155, " 🏷️ " + _toDisplayString(sub.sourceType), 1 /* TEXT */))
                                        : _createCommentVNode("v-if", true),
                                      (sub.prefix)
                                        ? (_openBlock(), _createElementBlock("span", _hoisted_156, " [" + _toDisplayString(sub.prefix) + "] ", 1 /* TEXT */))
                                        : _createCommentVNode("v-if", true),
                                      _createCommentVNode(" 启用/在线/错误状态 "),
                                      (sub.enabled === false)
                                        ? (_openBlock(), _createElementBlock("span", _hoisted_157, " ⏸️ 已停用 "))
                                        : (sub.status === 'error')
                                          ? (_openBlock(), _createElementBlock("span", {
                                              key: 3,
                                              title: sub.error || '上游订阅响应错误',
                                              class: "text-[10px] bg-rose-500/10 text-rose-400 px-2 py-0.5 rounded-full border border-rose-500/20 font-medium shrink-0 cursor-help"
                                            }, " ⚠️ 错误 ", 8 /* PROPS */, _hoisted_158))
                                          : (_openBlock(), _createElementBlock("span", _hoisted_159, " 🟢 " + _toDisplayString(sub.nodesCount || 0) + " 节点 ", 1 /* TEXT */))
                                    ]),
                                    _createCommentVNode(" 启用/停用 高质感胶囊开关 "),
                                    _createElementVNode("div", _hoisted_160, [
                                      _createElementVNode("button", {
                                        type: "button",
                                        onClick: $event => {sub.enabled = (sub.enabled === false ? true : false); toggleSubEnabled(sub);},
                                        class: _normalizeClass([sub.enabled !== false ? 'bg-emerald-500/15 border-emerald-500/40 text-emerald-300' : 'bg-slate-950 border-slate-800 text-slate-500 hover:text-slate-300', "px-2.5 py-1 rounded-xl border text-[11px] font-semibold flex items-center gap-1.5 transition-all cursor-pointer select-none hover:opacity-90 active:scale-95 shrink-0"]),
                                        title: sub.enabled !== false ? '点击停用该订阅源' : '点击启用该订阅源'
                                      }, [
                                        _createElementVNode("span", {
                                          class: _normalizeClass([sub.enabled !== false ? 'bg-emerald-400' : 'bg-slate-600', "w-2 h-2 rounded-full inline-block transition-all"])
                                        }, null, 2 /* CLASS */),
                                        _createElementVNode("span", null, _toDisplayString(sub.enabled !== false ? '启用中' : '已停用'), 1 /* TEXT */)
                                      ], 10 /* CLASS, PROPS */, _hoisted_161)
                                    ])
                                  ]),
                                  _createElementVNode("p", _hoisted_162, _toDisplayString(sub.url), 1 /* TEXT */),
                                  (sub.status === 'error' && sub.error)
                                    ? (_openBlock(), _createElementBlock("p", _hoisted_163, [
                                        _createElementVNode("span", null, "❌ 失败: " + _toDisplayString(sub.error), 1 /* TEXT */)
                                      ]))
                                    : _createCommentVNode("v-if", true)
                                ]),
                                _createCommentVNode(" 实时流量看板进度条 "),
                                (sub.userInfo)
                                  ? (_openBlock(), _createElementBlock("div", _hoisted_164, [
                                      _createElementVNode("div", _hoisted_165, [
                                        _cache[72] || (_cache[72] = _createElementVNode("span", { class: "text-slate-400" }, "已用 / 总量", -1 /* CACHED */)),
                                        _createElementVNode("span", _hoisted_166, [
                                          _createTextVNode(_toDisplayString(formatBytes(sub.userInfo.used)) + " / " + _toDisplayString(sub.userInfo.total > 0 ? formatBytes(sub.userInfo.total) : '无上限') + " ", 1 /* TEXT */),
                                          (sub.userInfo.percentUsed)
                                            ? (_openBlock(), _createElementBlock("span", _hoisted_167, "(" + _toDisplayString(sub.userInfo.percentUsed) + "%)", 1 /* TEXT */))
                                            : _createCommentVNode("v-if", true)
                                        ])
                                      ]),
                                      (sub.userInfo.total > 0)
                                        ? (_openBlock(), _createElementBlock("div", _hoisted_168, [
                                            _createElementVNode("div", {
                                              class: "h-full rounded-full bg-gradient-to-r from-cyan-500 to-blue-500",
                                              style: _normalizeStyle({ width: `${sub.userInfo.percentUsed}%` })
                                            }, null, 4 /* STYLE */)
                                          ]))
                                        : _createCommentVNode("v-if", true),
                                      _createElementVNode("div", _hoisted_169, [
                                        _createElementVNode("span", null, "📤 上传: " + _toDisplayString(formatBytes(sub.userInfo.upload)) + " | 📥 下载: " + _toDisplayString(formatBytes(sub.userInfo.download)), 1 /* TEXT */),
                                        _createElementVNode("span", {
                                          class: _normalizeClass([getSubExpireInfo(sub).isPermanent ? 'text-emerald-400' : 'text-amber-400', "font-medium"])
                                        }, _toDisplayString(getSubExpireInfo(sub).text) + " (" + _toDisplayString(getSubExpireInfo(sub).date) + ") ", 3 /* TEXT, CLASS */)
                                      ])
                                    ]))
                                  : (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
                                      _createCommentVNode(" 自建单节点 / 无上游流量接口展示 "),
                                      _createElementVNode("div", _hoisted_170, [
                                        _cache[74] || (_cache[74] = _createStaticVNode("<div class=\"flex items-center justify-between text-[11px]\"><div class=\"flex items-center gap-1.5 text-slate-400\"><span class=\"text-xs\">⚡</span><span>流量配额:</span><span class=\"text-cyan-300 font-mono font-medium\">无上限限制 (独享 VPS 宽带)</span></div><span class=\"text-[10px] bg-slate-900 border border-slate-800 text-slate-400 px-2 py-0.5 rounded-md font-mono\"> 自建节点 </span></div>", 1)),
                                        _createElementVNode("div", _hoisted_171, [
                                          _cache[73] || (_cache[73] = _createElementVNode("span", null, "📡 独立协议直连", -1 /* CACHED */)),
                                          _createElementVNode("span", {
                                            class: _normalizeClass([getSubExpireInfo(sub).isPermanent ? 'text-emerald-400' : 'text-amber-400', "font-medium"])
                                          }, _toDisplayString(getSubExpireInfo(sub).text) + " (" + _toDisplayString(getSubExpireInfo(sub).date) + ") ", 3 /* TEXT, CLASS */)
                                        ])
                                      ])
                                    ], 2112 /* STABLE_FRAGMENT, DEV_ROOT_FRAGMENT */)),
                                _createCommentVNode(" 卡片底部操作栏 (左侧地区选择+同步，右侧操作按钮) "),
                                _createElementVNode("div", _hoisted_172, [
                                  _createElementVNode("div", _hoisted_173, [
                                    _createCommentVNode(" 地区选择器 "),
                                    _createElementVNode("div", _hoisted_174, [
                                      _withDirectives(_createElementVNode("select", {
                                        "onUpdate:modelValue": $event => ((sub.defaultRegion) = $event),
                                        onChange: $event => {markDirty(); saveConfig();},
                                        class: "bg-transparent text-slate-300 border-none outline-none cursor-pointer text-[10px] font-medium"
                                      }, [...(_cache[75] || (_cache[75] = [
                                        _createStaticVNode("<option value=\"\">🤖 智能识别</option><option disabled class=\"text-slate-500 font-bold bg-slate-900\">── 仅单地区 VPS 可锁定 ──</option><option value=\"US\">🇺🇸 美国 (US)</option><option value=\"HK\">🇭🇰 香港 (HK)</option><option value=\"JP\">🇯🇵 日本 (JP)</option><option value=\"SG\">🇸🇬 新加坡 (SG)</option><option value=\"TW\">🇹🇼 台湾 (TW)</option><option value=\"KR\">🇰🇷 韩国 (KR)</option><option value=\"GB\">🇬🇧 英国 (GB)</option><option value=\"DE\">🇩🇪 德国 (DE)</option><option value=\"FR\">🇫🇷 法国 (FR)</option><option value=\"CA\">🇨🇦 加拿大 (CA)</option><option value=\"AU\">🇦🇺 澳大利亚 (AU)</option>", 13)
                                      ]))], 40 /* PROPS, NEED_HYDRATION */, _hoisted_175), [
                                        [_vModelSelect, sub.defaultRegion]
                                      ])
                                    ]),
                                    _createElementVNode("span", _hoisted_176, "🔄 " + _toDisplayString(sub.autoRefreshInterval === 0 ? '手动' : (sub.autoRefreshInterval >= 60 ? (sub.autoRefreshInterval/60) + 'h' : sub.autoRefreshInterval + 'm')), 1 /* TEXT */)
                                  ]),
                                  _createElementVNode("div", _hoisted_177, [
                                    (!currentUser.isGuest)
                                      ? (_openBlock(), _createElementBlock("button", {
                                          key: 0,
                                          onClick: $event => (toggleInspectNodes(sub)),
                                          class: "text-xs text-indigo-400 hover:text-indigo-300 transition-colors cursor-pointer flex items-center gap-1 font-medium"
                                        }, [
                                          _createElementVNode("span", null, _toDisplayString(activeInspectSubId === sub.id ? '收起节点 ▲' : '查看节点 ▼'), 1 /* TEXT */)
                                        ], 8 /* PROPS */, _hoisted_178))
                                      : _createCommentVNode("v-if", true),
                                    (!currentUser.isGuest)
                                      ? (_openBlock(), _createElementBlock("button", {
                                          key: 1,
                                          onClick: $event => (testSingleSub(sub)),
                                          class: "text-xs text-cyan-400 hover:text-cyan-300 transition-colors cursor-pointer"
                                        }, " 测试同步 ", 8 /* PROPS */, _hoisted_179))
                                      : _createCommentVNode("v-if", true),
                                    _createElementVNode("button", {
                                      onClick: $event => {sub.enabled = (sub.enabled === false ? true : false); toggleSubEnabled(sub);},
                                      class: _normalizeClass([sub.enabled !== false ? 'text-amber-400/90 hover:text-amber-300' : 'text-emerald-400 hover:text-emerald-300 font-semibold', "text-xs transition-colors cursor-pointer"])
                                    }, _toDisplayString(sub.enabled !== false ? '停用' : '启用'), 11 /* TEXT, CLASS, PROPS */, _hoisted_180),
                                    _createElementVNode("button", {
                                      onClick: $event => (openEditSubModal(sub)),
                                      class: "text-xs text-slate-400 hover:text-white transition-colors cursor-pointer"
                                    }, " 编辑 ", 8 /* PROPS */, _hoisted_181),
                                    _createElementVNode("button", {
                                      onClick: $event => (deleteSub(sub.id)),
                                      class: "text-xs text-rose-400 hover:text-rose-300 transition-colors cursor-pointer"
                                    }, " 删除 ", 8 /* PROPS */, _hoisted_182)
                                  ])
                                ]),
                                _createCommentVNode(" 展开的节点详情抽屉 "),
                                (activeInspectSubId === sub.id)
                                  ? (_openBlock(), _createElementBlock("div", _hoisted_183, [
                                      _createElementVNode("div", _hoisted_184, [
                                        _createElementVNode("div", _hoisted_185, [
                                          _createElementVNode("span", _hoisted_186, "📋 包含节点明细 (" + _toDisplayString(inspectNodesList.length) + " 个)", 1 /* TEXT */),
                                          _createElementVNode("span", _hoisted_187, [
                                            _createElementVNode("span", null, "⚡ 优选池: " + _toDisplayString(countAutoTestInSub(inspectNodesList)) + " / " + _toDisplayString(inspectNodesList.length), 1 /* TEXT */)
                                          ])
                                        ]),
                                        _createElementVNode("div", _hoisted_188, [
                                          _createElementVNode("button", {
                                            type: "button",
                                            onClick: $event => (bulkSetAutoTest(inspectNodesList, true)),
                                            class: "text-cyan-400 hover:text-cyan-300 transition-colors font-medium cursor-pointer"
                                          }, " ✅ 全部参与优选 ", 8 /* PROPS */, _hoisted_189),
                                          _cache[76] || (_cache[76] = _createElementVNode("span", { class: "text-slate-600" }, "|", -1 /* CACHED */)),
                                          _createElementVNode("button", {
                                            type: "button",
                                            onClick: $event => (bulkSetAutoTest(inspectNodesList, false)),
                                            class: "text-slate-400 hover:text-slate-200 transition-colors cursor-pointer"
                                          }, " 🚫 全部排除优选 ", 8 /* PROPS */, _hoisted_190)
                                        ])
                                      ]),
                                      inspectLoading
                                        ? (_openBlock(), _createElementBlock("div", _hoisted_191, [...(_cache[77] || (_cache[77] = [
                                            _createElementVNode("span", { class: "animate-spin inline-block mr-1.5" }, "⏳", -1 /* CACHED */),
                                            _createTextVNode(" 正在解析节点明细... ", -1 /* CACHED */)
                                          ]))]))
                                        : (!inspectNodesList.length)
                                          ? (_openBlock(), _createElementBlock("div", _hoisted_192, " 暂未解析到有效节点或上游订阅响应异常 "))
                                          : (_openBlock(), _createElementBlock("div", _hoisted_193, [
                                              (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(inspectNodesList, (n, nIdx) => {
                                                return (_openBlock(), _createElementBlock("div", {
                                                  key: nIdx,
                                                  class: "bg-slate-950 p-2.5 rounded-xl border border-slate-800/80 flex items-center justify-between text-xs gap-2 hover:border-slate-700 transition-all"
                                                }, [
                                                  _createElementVNode("div", _hoisted_194, [
                                                    _createElementVNode("div", _hoisted_195, _toDisplayString(n.name), 1 /* TEXT */),
                                                    _createElementVNode("div", _hoisted_196, _toDisplayString(n.server) + ":" + _toDisplayString(n.port), 1 /* TEXT */)
                                                  ]),
                                                  _createElementVNode("div", _hoisted_197, [
                                                    _createElementVNode("span", _hoisted_198, _toDisplayString(n.type), 1 /* TEXT */),
                                                    _createElementVNode("span", _hoisted_199, _toDisplayString(n.countryFlag) + " " + _toDisplayString(n.countryName), 1 /* TEXT */),
                                                    _createElementVNode("button", {
                                                      type: "button",
                                                      onClick: $event => (toggleNodeAutoTest(n)),
                                                      class: _normalizeClass([isNodeInAutoTest(n) ? 'bg-amber-500/15 text-amber-300 border-amber-500/30 hover:bg-amber-500/25' : 'bg-slate-900 text-slate-500 border-slate-800 hover:text-slate-400 line-through opacity-60', "text-[10px] font-bold px-2 py-0.5 rounded-lg border transition-all cursor-pointer flex items-center gap-0.5"]),
                                                      title: isNodeInAutoTest(n) ? '点击将该节点从自动优选池中排除' : '点击将该节点加入自动优选池'
                                                    }, [
                                                      _createElementVNode("span", null, _toDisplayString(isNodeInAutoTest(n) ? '⚡ 优选' : '🚫 排除'), 1 /* TEXT */)
                                                    ], 10 /* CLASS, PROPS */, _hoisted_200)
                                                  ])
                                                ]))
                                              }), 128 /* KEYED_FRAGMENT */))
                                            ]))
                                    ]))
                                  : _createCommentVNode("v-if", true)
                              ], 2 /* CLASS */))
                            }), 128 /* KEYED_FRAGMENT */))
                          ])
                        ], 2112 /* STABLE_FRAGMENT, DEV_ROOT_FRAGMENT */))
                  ]),
                  _createCommentVNode(" ⚡ 全局自动优选 (URLTest) 候选池深度定制卡片 "),
                  _createElementVNode("div", _hoisted_201, [
                    _createElementVNode("div", _hoisted_202, [
                      _cache[78] || (_cache[78] = _createStaticVNode("<div class=\"flex items-center gap-3\"><div class=\"w-10 h-10 rounded-2xl bg-gradient-to-tr from-amber-500/20 to-orange-500/20 border border-amber-500/30 flex items-center justify-center text-xl text-amber-400\"> ⚡ </div><div><h3 class=\"text-base font-bold text-white flex items-center gap-2\"><span>全局自动优选 (URLTest) 候选池定制</span><span class=\"text-[10px] bg-amber-500/10 text-amber-400 border border-amber-500/20 px-2 py-0.5 rounded-full font-mono\">精准节点池</span></h3><p class=\"text-xs text-slate-400\">自定义参与「⚡ 自动优选」与「🛡️ 故障转移」的节点范围，支持按地区圈定、按关键字包含/排除及手动勾选</p></div></div>", 1)),
                      (config.excludedAutoTestNodes && config.excludedAutoTestNodes.length > 0)
                        ? (_openBlock(), _createElementBlock("button", {
                            key: 0,
                            type: "button",
                            onClick: resetAllExcludedNodes,
                            class: "text-xs bg-slate-800 hover:bg-slate-700 text-slate-300 hover:text-white px-3 py-1.5 rounded-xl border border-slate-700 transition-colors cursor-pointer"
                          }, " 🔄 恢复全部 (已排除 " + _toDisplayString(config.excludedAutoTestNodes.length) + " 个) ", 9 /* TEXT, PROPS */, _hoisted_203))
                        : _createCommentVNode("v-if", true)
                    ]),
                    _createCommentVNode(" 优选范围模式切换 "),
                    _createElementVNode("div", _hoisted_204, [
                      _createElementVNode("div", null, [
                        _cache[81] || (_cache[81] = _createElementVNode("label", { class: "text-xs font-semibold text-slate-300 block mb-2" }, "1. 优选地区范围模式", -1 /* CACHED */)),
                        _createElementVNode("div", _hoisted_205, [
                          _createElementVNode("div", {
                            onClick: $event => {config.autoTestScope = 'all'; markDirty();},
                            class: _normalizeClass([config.autoTestScope !== 'custom' ? 'border-amber-500/50 bg-amber-500/10' : 'border-slate-800 bg-slate-950/60 hover:border-slate-700', "p-3.5 rounded-2xl border cursor-pointer transition-all flex items-center justify-between"])
                          }, [
                            _cache[79] || (_cache[79] = _createElementVNode("div", null, [
                              _createElementVNode("div", { class: "text-xs font-bold text-white flex items-center gap-1.5" }, [
                                _createElementVNode("span", null, "🌐 全地区节点参与优选")
                              ]),
                              _createElementVNode("div", { class: "text-[11px] text-slate-400 mt-0.5" }, "所有订阅源解析出的有效节点均进入优选池")
                            ], -1 /* CACHED */)),
                            (config.autoTestScope !== 'custom')
                              ? (_openBlock(), _createElementBlock("span", _hoisted_207, "✓"))
                              : _createCommentVNode("v-if", true)
                          ], 10 /* CLASS, PROPS */, _hoisted_206),
                          _createElementVNode("div", {
                            onClick: $event => {config.autoTestScope = 'custom'; markDirty();},
                            class: _normalizeClass([config.autoTestScope === 'custom' ? 'border-amber-500/50 bg-amber-500/10' : 'border-slate-800 bg-slate-950/60 hover:border-slate-700', "p-3.5 rounded-2xl border cursor-pointer transition-all flex items-center justify-between"])
                          }, [
                            _cache[80] || (_cache[80] = _createElementVNode("div", null, [
                              _createElementVNode("div", { class: "text-xs font-bold text-white flex items-center gap-1.5" }, [
                                _createElementVNode("span", null, "🎯 仅限指定国家/地区优选")
                              ]),
                              _createElementVNode("div", { class: "text-[11px] text-slate-400 mt-0.5" }, "仅在下方勾选的主流国家节点中测速选择")
                            ], -1 /* CACHED */)),
                            (config.autoTestScope === 'custom')
                              ? (_openBlock(), _createElementBlock("span", _hoisted_209, "✓"))
                              : _createCommentVNode("v-if", true)
                          ], 10 /* CLASS, PROPS */, _hoisted_208)
                        ])
                      ]),
                      _createCommentVNode(" 地区多选药丸列表 (当选择 custom 时展开) "),
                      (config.autoTestScope === 'custom')
                        ? (_openBlock(), _createElementBlock("div", _hoisted_210, [
                            _createElementVNode("div", _hoisted_211, [
                              _cache[83] || (_cache[83] = _createElementVNode("span", { class: "font-semibold text-slate-300" }, "勾选参与自动优选的国家/地区：", -1 /* CACHED */)),
                              _createElementVNode("div", _hoisted_212, [
                                _createElementVNode("button", {
                                  type: "button",
                                  onClick: selectCommonRegions,
                                  class: "text-amber-400 hover:text-amber-300 font-medium cursor-pointer"
                                }, "常用四国 (港日新美)", 8 /* PROPS */, _hoisted_213),
                                _cache[82] || (_cache[82] = _createElementVNode("span", { class: "text-slate-600" }, "|", -1 /* CACHED */)),
                                _createElementVNode("button", {
                                  type: "button",
                                  onClick: selectAllRegions,
                                  class: "text-cyan-400 hover:text-cyan-300 cursor-pointer"
                                }, "全选", 8 /* PROPS */, _hoisted_214)
                              ])
                            ]),
                            _createElementVNode("div", _hoisted_215, [
                              (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(availableAutoTestRegions, (reg) => {
                                return (_openBlock(), _createElementBlock("button", {
                                  key: reg.code,
                                  type: "button",
                                  onClick: $event => (toggleRegionInAutoTest(reg.code)),
                                  class: _normalizeClass([isRegionSelectedForAutoTest(reg.code) ? 'bg-amber-500/20 border-amber-500/40 text-amber-300 font-semibold' : 'bg-slate-900 border-slate-800 text-slate-500 hover:text-slate-300', "text-xs px-3 py-1.5 rounded-xl border transition-all cursor-pointer flex items-center gap-1.5"])
                                }, [
                                  _createElementVNode("span", null, _toDisplayString(reg.flag) + " " + _toDisplayString(reg.name) + " (" + _toDisplayString(reg.code) + ")", 1 /* TEXT */),
                                  (isRegionSelectedForAutoTest(reg.code))
                                    ? (_openBlock(), _createElementBlock("span", _hoisted_217, "✓"))
                                    : _createCommentVNode("v-if", true)
                                ], 10 /* CLASS, PROPS */, _hoisted_216))
                              }), 128 /* KEYED_FRAGMENT */))
                            ])
                          ]))
                        : _createCommentVNode("v-if", true),
                      _createCommentVNode(" 关键词包含与排除筛选 "),
                      _createElementVNode("div", _hoisted_218, [
                        _createElementVNode("div", null, [
                          _cache[84] || (_cache[84] = _createElementVNode("label", { class: "text-xs font-semibold text-slate-300 block mb-1" }, "2. 优选包含关键词 (选填)", -1 /* CACHED */)),
                          _withDirectives(_createElementVNode("input", {
                            "onUpdate:modelValue": $event => ((config.autoTestIncludeKeywords) = $event),
                            onInput: markDirty,
                            type: "text",
                            placeholder: "如: 专线|高速|BGP|01 (正则/关键词)",
                            class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3.5 py-2 text-xs text-white focus:outline-none focus:border-amber-500 font-mono"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_219), [
                            [_vModelText, config.autoTestIncludeKeywords]
                          ]),
                          _cache[85] || (_cache[85] = _createElementVNode("p", { class: "text-[10px] text-slate-500 mt-1" }, "仅节点名包含此关键词才参与优选，留空不限制", -1 /* CACHED */))
                        ]),
                        _createElementVNode("div", null, [
                          _cache[86] || (_cache[86] = _createElementVNode("label", { class: "text-xs font-semibold text-slate-300 block mb-1" }, "3. 优选排除关键词 (选填)", -1 /* CACHED */)),
                          _withDirectives(_createElementVNode("input", {
                            "onUpdate:modelValue": $event => ((config.autoTestExcludeKeywords) = $event),
                            onInput: markDirty,
                            type: "text",
                            placeholder: "如: 2x|3x|高倍率|慢速 (正则/关键词)",
                            class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3.5 py-2 text-xs text-white focus:outline-none focus:border-amber-500 font-mono"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_220), [
                            [_vModelText, config.autoTestExcludeKeywords]
                          ]),
                          _cache[87] || (_cache[87] = _createElementVNode("p", { class: "text-[10px] text-slate-500 mt-1" }, "节点名包含此关键词将自动从优选池中剔除", -1 /* CACHED */))
                        ])
                      ])
                    ])
                  ]),
                  _createCommentVNode(" 节点清洗与国旗 Emoji 注入配置卡片 (Sub-Store 核心特性) "),
                  _createElementVNode("div", _hoisted_221, [
                    _cache[103] || (_cache[103] = _createStaticVNode("<div class=\"flex items-center justify-between pb-4 border-b border-slate-800\"><div class=\"flex items-center gap-3\"><div class=\"w-10 h-10 rounded-2xl bg-gradient-to-tr from-cyan-500/20 to-blue-500/20 border border-cyan-500/30 flex items-center justify-center text-xl\"> 🏷️ </div><div><h3 class=\"text-base font-bold text-white flex items-center gap-2\"><span>节点美化与批量清洗重命名</span><span class=\"text-[10px] bg-cyan-500/10 text-cyan-400 border border-cyan-500/20 px-2 py-0.5 rounded-full font-mono\">Sub-Store 管道增强</span></h3><p class=\"text-xs text-slate-400\">自动智能前置国家/地区国旗 Emoji，并清洗机场杂乱的倍率与广告后缀</p></div></div></div>", 1)),
                    _createCommentVNode(" 开关控制网格 "),
                    _createElementVNode("div", _hoisted_222, [
                      _createCommentVNode(" 自动国旗 Emoji 开关 "),
                      _createElementVNode("div", _hoisted_223, [
                        _cache[89] || (_cache[89] = _createElementVNode("div", null, [
                          _createElementVNode("div", { class: "text-sm font-semibold text-white flex items-center gap-2" }, [
                            _createElementVNode("span", null, "🇨🇳 国旗 Emoji 注入"),
                            _createElementVNode("span", { class: "text-[10px] bg-emerald-500/10 text-emerald-400 px-1.5 py-0.2 rounded border border-emerald-500/20" }, "智能前置")
                          ]),
                          _createElementVNode("div", { class: "text-xs text-slate-400 mt-1" }, "自动识别 25+ 国家地区并前置国旗，智能去重")
                        ], -1 /* CACHED */)),
                        _createElementVNode("label", _hoisted_224, [
                          _withDirectives(_createElementVNode("input", {
                            type: "checkbox",
                            "onUpdate:modelValue": $event => ((config.enableAutoFlags) = $event),
                            onChange: markDirty,
                            class: "sr-only peer"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_225), [
                            [_vModelCheckbox, config.enableAutoFlags]
                          ]),
                          _cache[88] || (_cache[88] = _createElementVNode("div", { class: "w-11 h-6 bg-slate-800 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-slate-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-cyan-500" }, null, -1 /* CACHED */))
                        ])
                      ]),
                      _createCommentVNode(" 自动清除倍率与广告 "),
                      _createElementVNode("div", _hoisted_226, [
                        _cache[91] || (_cache[91] = _createElementVNode("div", null, [
                          _createElementVNode("div", { class: "text-sm font-semibold text-white flex items-center gap-2" }, [
                            _createElementVNode("span", null, "🧹 清除广告与倍率"),
                            _createElementVNode("span", { class: "text-[10px] bg-cyan-500/10 text-cyan-400 px-1.5 py-0.2 rounded border border-cyan-500/20" }, "洁净净化")
                          ]),
                          _createElementVNode("div", { class: "text-xs text-slate-400 mt-1" }, "清洗 (1.5x)、[0.2倍率]、剩余流量、官网链接等")
                        ], -1 /* CACHED */)),
                        _createElementVNode("label", _hoisted_227, [
                          _withDirectives(_createElementVNode("input", {
                            type: "checkbox",
                            "onUpdate:modelValue": $event => ((config.enableCleanAdAndRate) = $event),
                            onChange: markDirty,
                            class: "sr-only peer"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_228), [
                            [_vModelCheckbox, config.enableCleanAdAndRate]
                          ]),
                          _cache[90] || (_cache[90] = _createElementVNode("div", { class: "w-11 h-6 bg-slate-800 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-slate-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-cyan-500" }, null, -1 /* CACHED */))
                        ])
                      ]),
                      _createCommentVNode(" 服务器域名辅助识别 "),
                      _createElementVNode("div", _hoisted_229, [
                        _cache[93] || (_cache[93] = _createElementVNode("div", null, [
                          _createElementVNode("div", { class: "text-sm font-semibold text-white flex items-center gap-2" }, [
                            _createElementVNode("span", null, "🌐 服务器域名辅助识别"),
                            _createElementVNode("span", { class: "text-[10px] bg-indigo-500/10 text-indigo-400 px-1.5 py-0.2 rounded border border-indigo-500/20" }, "名称匹配")
                          ]),
                          _createElementVNode("div", { class: "text-xs text-slate-400 mt-1" }, "节点名无地区时，从服务器域名中的国家或城市标识辅助判断；不会查询 IP 数据库")
                        ], -1 /* CACHED */)),
                        _createElementVNode("label", _hoisted_230, [
                          _withDirectives(_createElementVNode("input", {
                            type: "checkbox",
                            "onUpdate:modelValue": $event => ((config.enableGeoIpLookup) = $event),
                            onChange: markDirty,
                            class: "sr-only peer"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_231), [
                            [_vModelCheckbox, config.enableGeoIpLookup]
                          ]),
                          _cache[92] || (_cache[92] = _createElementVNode("div", { class: "w-11 h-6 bg-slate-800 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-slate-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-cyan-500" }, null, -1 /* CACHED */))
                        ])
                      ])
                    ]),
                    _createCommentVNode(" 自定义正则重命名规则管理器 "),
                    _createElementVNode("div", _hoisted_232, [
                      _createElementVNode("div", _hoisted_233, [
                        _cache[95] || (_cache[95] = _createElementVNode("span", { class: "text-xs font-bold text-slate-300" }, "⚙️ 自定义批量替换 / 正则重命名规则", -1 /* CACHED */)),
                        _createElementVNode("button", {
                          type: "button",
                          onClick: addRenameRule,
                          class: "text-xs text-cyan-400 hover:text-cyan-300 font-medium flex items-center gap-1 cursor-pointer"
                        }, [...(_cache[94] || (_cache[94] = [
                          _createElementVNode("span", null, "➕ 添加替换规则", -1 /* CACHED */)
                        ]))], 8 /* PROPS */, _hoisted_234)
                      ]),
                      _createCommentVNode(" 规则列表 "),
                      (config.customRenameRules && config.customRenameRules.length > 0)
                        ? (_openBlock(), _createElementBlock("div", _hoisted_235, [
                            (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(config.customRenameRules, (rule, rIdx) => {
                              return (_openBlock(), _createElementBlock("div", {
                                key: rIdx,
                                class: "flex items-center gap-2 bg-slate-900/90 p-2.5 rounded-xl border border-slate-800 text-xs"
                              }, [
                                _createElementVNode("span", _hoisted_236, _toDisplayString(rIdx + 1), 1 /* TEXT */),
                                _withDirectives(_createElementVNode("input", {
                                  "onUpdate:modelValue": $event => ((rule.search) = $event),
                                  onInput: markDirty,
                                  type: "text",
                                  placeholder: "查找内容 (如: 专线- 或 (?i)BGP)",
                                  class: "flex-1 bg-slate-950 border border-slate-800 rounded-lg px-2.5 py-1.5 text-white font-mono text-xs focus:outline-none focus:border-cyan-500"
                                }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_237), [
                                  [_vModelText, rule.search]
                                ]),
                                _cache[97] || (_cache[97] = _createElementVNode("span", { class: "text-slate-500" }, "➔", -1 /* CACHED */)),
                                _withDirectives(_createElementVNode("input", {
                                  "onUpdate:modelValue": $event => ((rule.replace) = $event),
                                  onInput: markDirty,
                                  type: "text",
                                  placeholder: "替换为 (留空则删除)",
                                  class: "flex-1 bg-slate-950 border border-slate-800 rounded-lg px-2.5 py-1.5 text-white font-mono text-xs focus:outline-none focus:border-cyan-500"
                                }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_238), [
                                  [_vModelText, rule.replace]
                                ]),
                                _createElementVNode("label", _hoisted_239, [
                                  _withDirectives(_createElementVNode("input", {
                                    type: "checkbox",
                                    "onUpdate:modelValue": $event => ((rule.isRegex) = $event),
                                    onChange: markDirty,
                                    class: "rounded bg-slate-950 border-slate-800 text-cyan-500 focus:ring-0"
                                  }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_240), [
                                    [_vModelCheckbox, rule.isRegex]
                                  ]),
                                  _cache[96] || (_cache[96] = _createElementVNode("span", null, "正则", -1 /* CACHED */))
                                ]),
                                _createElementVNode("button", {
                                  type: "button",
                                  onClick: $event => (removeRenameRule(rIdx)),
                                  class: "text-slate-500 hover:text-rose-400 p-1 cursor-pointer transition-colors",
                                  title: "删除此规则"
                                }, " × ", 8 /* PROPS */, _hoisted_241)
                              ]))
                            }), 128 /* KEYED_FRAGMENT */))
                          ]))
                        : (_openBlock(), _createElementBlock("div", _hoisted_242, [...(_cache[98] || (_cache[98] = [
                            _createTextVNode(" 暂未添加自定义替换规则，可点击右上角添加。例如将 ", -1 /* CACHED */),
                            _createElementVNode("code", { class: "text-cyan-400 font-mono" }, "专线-", -1 /* CACHED */),
                            _createTextVNode(" 替换为 ", -1 /* CACHED */),
                            _createElementVNode("code", { class: "text-emerald-400 font-mono" }, "[IEPL] ", -1 /* CACHED */),
                            _createTextVNode("。 ", -1 /* CACHED */)
                          ]))]))
                    ]),
                    _createCommentVNode(" 实时效果预览测试器 "),
                    _createElementVNode("div", _hoisted_243, [
                      _cache[102] || (_cache[102] = _createElementVNode("div", { class: "text-xs font-bold text-slate-300 flex items-center justify-between" }, [
                        _createElementVNode("span", null, "⚡ 实时效果预览测试 (Live Preview)"),
                        _createElementVNode("span", { class: "text-[10px] text-slate-500" }, "可同时测试节点名、服务器 IP / 域名，实时查看国旗注入效果")
                      ], -1 /* CACHED */)),
                      _createElementVNode("div", _hoisted_244, [
                        _createElementVNode("div", null, [
                          _cache[99] || (_cache[99] = _createElementVNode("label", { class: "text-[11px] text-slate-400 block mb-1" }, "测试节点名称 (Name)", -1 /* CACHED */)),
                          _withDirectives(_createElementVNode("input", {
                            "onUpdate:modelValue": $event => ((testSampleNodeName) = $event),
                            type: "text",
                            placeholder: "例如: VIP 专用线路 (1.5x)",
                            class: "w-full bg-slate-900 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white focus:outline-none focus:border-cyan-500 font-mono"
                          }, null, 8 /* PROPS */, _hoisted_245), [
                            [_vModelText, testSampleNodeName]
                          ])
                        ]),
                        _createElementVNode("div", null, [
                          _cache[100] || (_cache[100] = _createElementVNode("label", { class: "text-[11px] text-slate-400 block mb-1" }, "测试服务器 IP / 域名 (Server)", -1 /* CACHED */)),
                          _withDirectives(_createElementVNode("input", {
                            "onUpdate:modelValue": $event => ((testSampleServerHost) = $event),
                            type: "text",
                            placeholder: "例如: 1.1.1.1 或 hk-01.example.com",
                            class: "w-full bg-slate-900 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white focus:outline-none focus:border-cyan-500 font-mono"
                          }, null, 8 /* PROPS */, _hoisted_246), [
                            [_vModelText, testSampleServerHost]
                          ])
                        ]),
                        _createElementVNode("div", null, [
                          _cache[101] || (_cache[101] = _createElementVNode("label", { class: "text-[11px] text-cyan-400 block mb-1" }, "清洗与注入后输出 (最终效果)", -1 /* CACHED */)),
                          _createElementVNode("div", _hoisted_247, _toDisplayString(previewRenamedResult || '等待输入...'), 1 /* TEXT */)
                        ])
                      ])
                    ])
                  ]),
                  _createCommentVNode(" 服务端真实测速与死节点剔除配置卡片 (Backend Latency & Dead Node Filter) "),
                  _createElementVNode("div", _hoisted_248, [
                    _cache[117] || (_cache[117] = _createStaticVNode("<div class=\"flex items-center justify-between pb-4 border-b border-slate-800\"><div class=\"flex items-center gap-3\"><div class=\"w-10 h-10 rounded-2xl bg-gradient-to-tr from-amber-500/20 to-rose-500/20 border border-amber-500/30 flex items-center justify-center text-xl\"> ⚡ </div><div><h3 class=\"text-base font-bold text-white flex items-center gap-2\"><span>服务端真实测速与死节点剔除</span><span class=\"text-[10px] bg-amber-500/10 text-amber-400 border border-amber-500/20 px-2 py-0.5 rounded-full font-mono\">Backend Latency Check</span></h3><p class=\"text-xs text-slate-400\">生成订阅或点击检测时由服务端执行 TCP 连通性测速，可过滤超时节点或按延迟排序</p></div></div></div>", 1)),
                    _createCommentVNode(" 开关与参数配置网格 "),
                    _createElementVNode("div", _hoisted_249, [
                      _createCommentVNode(" 死节点自动剔除开关 "),
                      _createElementVNode("div", _hoisted_250, [
                        _cache[105] || (_cache[105] = _createElementVNode("div", null, [
                          _createElementVNode("div", { class: "text-sm font-semibold text-white flex items-center gap-2" }, [
                            _createElementVNode("span", null, "❌ 自动剔除死节点"),
                            _createElementVNode("span", { class: "text-[10px] bg-rose-500/10 text-rose-400 px-1.5 py-0.2 rounded border border-rose-500/20" }, "健康过滤")
                          ]),
                          _createElementVNode("div", { class: "text-xs text-slate-400 mt-1" }, "自动过滤不可达或超时的失效节点，确保客户端只收到可用节点")
                        ], -1 /* CACHED */)),
                        _createElementVNode("label", _hoisted_251, [
                          _withDirectives(_createElementVNode("input", {
                            type: "checkbox",
                            "onUpdate:modelValue": $event => ((config.enableDeadNodeFilter) = $event),
                            onChange: markDirty,
                            class: "sr-only peer"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_252), [
                            [_vModelCheckbox, config.enableDeadNodeFilter]
                          ]),
                          _cache[104] || (_cache[104] = _createElementVNode("div", { class: "w-11 h-6 bg-slate-800 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-slate-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-amber-500" }, null, -1 /* CACHED */))
                        ])
                      ]),
                      _createCommentVNode(" 按延迟优选排序开关 "),
                      _createElementVNode("div", _hoisted_253, [
                        _cache[107] || (_cache[107] = _createElementVNode("div", null, [
                          _createElementVNode("div", { class: "text-sm font-semibold text-white flex items-center gap-2" }, [
                            _createElementVNode("span", null, "⚡ 按延迟优选排序"),
                            _createElementVNode("span", { class: "text-[10px] bg-cyan-500/10 text-cyan-400 px-1.5 py-0.2 rounded border border-cyan-500/20" }, "极速前置")
                          ]),
                          _createElementVNode("div", { class: "text-xs text-slate-400 mt-1" }, "按握手延迟由低到高自动排序，最快节点排列在列表最前面")
                        ], -1 /* CACHED */)),
                        _createElementVNode("label", _hoisted_254, [
                          _withDirectives(_createElementVNode("input", {
                            type: "checkbox",
                            "onUpdate:modelValue": $event => ((config.enableLatencySort) = $event),
                            onChange: markDirty,
                            class: "sr-only peer"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_255), [
                            [_vModelCheckbox, config.enableLatencySort]
                          ]),
                          _cache[106] || (_cache[106] = _createElementVNode("div", { class: "w-11 h-6 bg-slate-800 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-slate-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-amber-500" }, null, -1 /* CACHED */))
                        ])
                      ]),
                      _createCommentVNode(" 超时判定阈值输入 "),
                      _createElementVNode("div", _hoisted_256, [
                        _cache[108] || (_cache[108] = _createElementVNode("div", { class: "flex-1 mr-3" }, [
                          _createElementVNode("div", { class: "text-sm font-semibold text-white flex items-center gap-2" }, [
                            _createElementVNode("span", null, "⏱️ 超时判定阈值"),
                            _createElementVNode("span", { class: "text-[10px] bg-indigo-500/10 text-indigo-400 px-1.5 py-0.2 rounded border border-indigo-500/20" }, "毫秒 (ms)")
                          ]),
                          _createElementVNode("div", { class: "text-xs text-slate-400 mt-1" }, "响应耗时超出该阈值则判定为失效死节点")
                        ], -1 /* CACHED */)),
                        _createElementVNode("div", _hoisted_257, [
                          _withDirectives(_createElementVNode("input", {
                            type: "number",
                            "onUpdate:modelValue": $event => ((config.latencyTimeoutMs) = $event),
                            onInput: markDirty,
                            step: "200",
                            min: "500",
                            max: "10000",
                            placeholder: "2000",
                            class: "w-full bg-slate-900 border border-slate-800 rounded-xl px-2.5 py-1.5 text-xs text-white text-center font-mono focus:outline-none focus:border-amber-500"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_258), [
                            [
                              _vModelText,
                              config.latencyTimeoutMs,
                              void 0,
                              { number: true }
                            ]
                          ])
                        ])
                      ])
                    ]),
                    _createCommentVNode(" 在线连通性一键测速测试器 "),
                    _createElementVNode("div", _hoisted_259, [
                      _createElementVNode("div", _hoisted_260, [
                        _createElementVNode("div", _hoisted_261, [
                          _createElementVNode("div", _hoisted_262, [
                            _cache[110] || (_cache[110] = _createElementVNode("span", null, "⚡ 全量节点连通性测速面板 (Live Health Monitor)", -1 /* CACHED */)),
                            healthTesting
                              ? (_openBlock(), _createElementBlock("span", _hoisted_263, [...(_cache[109] || (_cache[109] = [
                                  _createElementVNode("svg", {
                                    class: "animate-spin h-3.5 w-3.5",
                                    viewBox: "0 0 24 24"
                                  }, [
                                    _createElementVNode("circle", {
                                      class: "opacity-25",
                                      cx: "12",
                                      cy: "12",
                                      r: "10",
                                      stroke: "currentColor",
                                      "stroke-width": "4",
                                      fill: "none"
                                    }),
                                    _createElementVNode("path", {
                                      class: "opacity-75",
                                      fill: "currentColor",
                                      d: "M4 12a8 8 0 018-8v8z"
                                    })
                                  ], -1 /* CACHED */),
                                  _createTextVNode(" 正在并发测速中... ", -1 /* CACHED */)
                                ]))]))
                              : _createCommentVNode("v-if", true)
                          ]),
                          _cache[111] || (_cache[111] = _createElementVNode("div", { class: "text-[11px] text-slate-500" }, "点击按钮发起真实网络握手探测，实时查看每个节点的可用性与延迟", -1 /* CACHED */))
                        ]),
                        _createElementVNode("button", {
                          type: "button",
                          onClick: runNodeHealthCheck,
                          disabled: healthTesting,
                          class: "px-4 py-2 bg-gradient-to-r from-amber-500 to-rose-600 hover:from-amber-400 hover:to-rose-500 disabled:opacity-50 text-white text-xs font-semibold rounded-xl shadow-lg shadow-amber-500/20 transition-all flex items-center gap-1.5 cursor-pointer"
                        }, [...(_cache[112] || (_cache[112] = [
                          _createElementVNode("span", null, "⚡ 立即执行全量测速", -1 /* CACHED */)
                        ]))], 8 /* PROPS */, _hoisted_264)
                      ]),
                      _createCommentVNode(" 统计指示条 "),
                      healthResults
                        ? (_openBlock(), _createElementBlock("div", _hoisted_265, [
                            _createElementVNode("div", _hoisted_266, [
                              _cache[113] || (_cache[113] = _createElementVNode("span", { class: "text-slate-400" }, "总节点数", -1 /* CACHED */)),
                              _createElementVNode("span", _hoisted_267, _toDisplayString(healthResults.totalNodes), 1 /* TEXT */)
                            ]),
                            _createElementVNode("div", _hoisted_268, [
                              _cache[114] || (_cache[114] = _createElementVNode("span", { class: "text-emerald-400" }, "🟢 正常存活", -1 /* CACHED */)),
                              _createElementVNode("span", _hoisted_269, _toDisplayString(healthResults.aliveCount), 1 /* TEXT */)
                            ]),
                            _createElementVNode("div", _hoisted_270, [
                              _cache[115] || (_cache[115] = _createElementVNode("span", { class: "text-rose-400" }, "🔴 超时/离线", -1 /* CACHED */)),
                              _createElementVNode("span", _hoisted_271, _toDisplayString(healthResults.deadCount), 1 /* TEXT */)
                            ]),
                            _createElementVNode("div", _hoisted_272, [
                              _cache[116] || (_cache[116] = _createElementVNode("span", { class: "text-cyan-400" }, "⚡ 平均延迟", -1 /* CACHED */)),
                              _createElementVNode("span", _hoisted_273, _toDisplayString(healthResults.avgLatency) + " ms", 1 /* TEXT */)
                            ])
                          ]))
                        : _createCommentVNode("v-if", true),
                      _createCommentVNode(" 节点测速明细列表 "),
                      (healthResults && healthResults.proxies && healthResults.proxies.length > 0)
                        ? (_openBlock(), _createElementBlock("div", _hoisted_274, [
                            (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(healthResults.proxies, (node, nIdx) => {
                              return (_openBlock(), _createElementBlock("div", {
                                key: nIdx,
                                class: "flex items-center justify-between bg-slate-900/80 border border-slate-800/80 rounded-xl px-3 py-2 text-xs"
                              }, [
                                _createElementVNode("div", _hoisted_275, [
                                  _createElementVNode("span", _hoisted_276, _toDisplayString(nIdx + 1), 1 /* TEXT */),
                                  _createElementVNode("span", _hoisted_277, _toDisplayString(node.name), 1 /* TEXT */),
                                  _createElementVNode("span", _hoisted_278, _toDisplayString(node.server) + ":" + _toDisplayString(node.port), 1 /* TEXT */)
                                ]),
                                _createElementVNode("div", _hoisted_279, [
                                  (node.alive && node.latency < 150)
                                    ? (_openBlock(), _createElementBlock("span", _hoisted_280, " 🟢 " + _toDisplayString(node.latency) + " ms ", 1 /* TEXT */))
                                    : (node.alive)
                                      ? (_openBlock(), _createElementBlock("span", _hoisted_281, " 🟡 " + _toDisplayString(node.latency) + " ms ", 1 /* TEXT */))
                                      : (_openBlock(), _createElementBlock("span", {
                                          key: 2,
                                          class: "px-2 py-0.5 rounded-md bg-rose-500/10 text-rose-400 border border-rose-500/20 font-semibold",
                                          title: node.error || 'TIMEOUT'
                                        }, " 🔴 离线 / 超时 ", 8 /* PROPS */, _hoisted_282))
                                ])
                              ]))
                            }), 128 /* KEYED_FRAGMENT */))
                          ]))
                        : (!healthTesting)
                          ? (_openBlock(), _createElementBlock("div", _hoisted_283, " 尚未执行测速，点击上方「立即执行全量测速」即可并发探测所有上游节点的真实网络状态。 "))
                          : _createCommentVNode("v-if", true)
                    ])
                  ])
                ], 512 /* NEED_PATCH */), [
                  [_vShow, activeTab === 'subs']
                ]),
                _createCommentVNode(" ========================================== "),
                _createCommentVNode(" Tab: Universal SubConverter 通用订阅转换 "),
                _createCommentVNode(" ========================================== "),
                _withDirectives(_createElementVNode("div", _hoisted_284, [
                  _createCommentVNode(" 头部介绍 Banner "),
                  _createElementVNode("div", _hoisted_285, [
                    _createElementVNode("div", _hoisted_286, [
                      _cache[119] || (_cache[119] = _createStaticVNode("<div class=\"space-y-1.5\"><div class=\"flex items-center gap-2.5\"><span class=\"text-2xl\">🔄</span><h2 class=\"text-lg sm:text-xl font-bold text-white tracking-wide\">通用订阅格式转换 (Universal SubConverter)</h2><span class=\"text-[10px] bg-cyan-500/10 text-cyan-300 px-2 py-0.5 rounded-full border border-cyan-500/25 font-semibold\">受支持协议转换</span></div><p class=\"text-xs text-slate-400 max-w-3xl leading-relaxed\"> 支持商业机场、自建单节点 (VLESS/VMess/Trojan/SS/Hy2/TUIC)、Base64、Clash YAML 与 Sing-Box JSON。系统会校验目标客户端能力，跳过无法可靠表达的节点，并可透传上游流量与到期信息。 </p></div>", 1)),
                      _createElementVNode("div", _hoisted_287, [
                        _createElementVNode("button", {
                          type: "button",
                          onClick: loadCurrentAggregatedIntoConverter,
                          class: "px-3.5 py-2 bg-gradient-to-r from-cyan-500/20 to-blue-500/20 hover:from-cyan-500/30 hover:to-blue-500/30 border border-cyan-500/30 text-cyan-300 text-xs rounded-xl font-semibold transition-all flex items-center gap-2 cursor-pointer shadow-lg shadow-cyan-500/5",
                          title: "自动将当前后台已启用的节点与订阅作为源地址填入"
                        }, [...(_cache[118] || (_cache[118] = [
                          _createElementVNode("span", null, "📥 载入当前聚合节点", -1 /* CACHED */)
                        ]))], 8 /* PROPS */, _hoisted_288)
                      ])
                    ])
                  ]),
                  _createCommentVNode(" 主转换控制面板 "),
                  _createElementVNode("div", _hoisted_289, [
                    _createCommentVNode(" 左侧：输入与转换配置 (7 cols) "),
                    _createElementVNode("div", _hoisted_290, [
                      _createCommentVNode(" 1. 源订阅输入卡片 "),
                      _createElementVNode("div", _hoisted_291, [
                        _createElementVNode("div", _hoisted_292, [
                          _cache[120] || (_cache[120] = _createElementVNode("label", { class: "text-xs font-bold text-white flex items-center gap-2" }, [
                            _createElementVNode("span", { class: "text-cyan-400" }, "1."),
                            _createElementVNode("span", null, "源订阅链接 / 节点文本 / 规则配置 *")
                          ], -1 /* CACHED */)),
                          _createElementVNode("div", _hoisted_293, [
                            (converterForm.url)
                              ? (_openBlock(), _createElementBlock("button", {
                                  key: 0,
                                  type: "button",
                                  onClick: $event => (converterForm.url = ''),
                                  class: "text-slate-500 hover:text-slate-300 text-[11px] transition-colors cursor-pointer"
                                }, " 清空 ", 8 /* PROPS */, _hoisted_294))
                              : _createCommentVNode("v-if", true)
                          ])
                        ]),
                        _createElementVNode("div", _hoisted_295, [
                          _withDirectives(_createElementVNode("textarea", {
                            "onUpdate:modelValue": $event => ((converterForm.url) = $event),
                            rows: "5",
                            placeholder: "支持粘贴以下任意格式（多链接支持换行或 | 分隔合并）：\n• 机场/自建 HTTP(S) 订阅直链 (如 https://domain/sub/...)\n• 自建单节点/多节点链接 (vless://, vmess://, trojan://, ss://, hy2://, tuic://)\n• Base64 订阅文本\n• Clash YAML 源码 / Sing-Box JSON",
                            class: "w-full bg-slate-950 border border-slate-800 rounded-2xl p-3.5 text-xs text-cyan-300 font-mono focus:outline-none focus:border-cyan-500 transition-colors custom-scrollbar leading-relaxed resize-y"
                          }, null, 8 /* PROPS */, _hoisted_296), [
                            [_vModelText, converterForm.url]
                          ])
                        ]),
                        _cache[121] || (_cache[121] = _createElementVNode("p", { class: "text-[11px] text-slate-500" }, "💡 提示：输入多个订阅链接时，系统将自动并发拉取并智能去重合并为一个大节点池。", -1 /* CACHED */))
                      ]),
                      _createCommentVNode(" 2. 目标格式选择矩阵 "),
                      _createElementVNode("div", _hoisted_297, [
                        _cache[122] || (_cache[122] = _createElementVNode("label", { class: "text-xs font-bold text-white flex items-center gap-2" }, [
                          _createElementVNode("span", { class: "text-cyan-400" }, "2."),
                          _createElementVNode("span", null, "选择目标客户端 / 输出格式 *")
                        ], -1 /* CACHED */)),
                        _createElementVNode("div", _hoisted_298, [
                          (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(converterTargetFormats, (fmt) => {
                            return (_openBlock(), _createElementBlock("button", {
                              type: "button",
                              key: fmt.key,
                              onClick: $event => (converterForm.target = fmt.key),
                              class: _normalizeClass([converterForm.target === fmt.key ? 'bg-cyan-500/20 border-cyan-500/50 text-cyan-300 shadow-md shadow-cyan-500/10' : 'bg-slate-950 border-slate-800 text-slate-400 hover:text-slate-200 hover:border-slate-700', "border rounded-2xl p-3 text-left transition-all flex flex-col justify-between gap-1.5 cursor-pointer relative"])
                            }, [
                              _createElementVNode("div", _hoisted_300, [
                                _createElementVNode("span", _hoisted_301, _toDisplayString(fmt.icon), 1 /* TEXT */),
                                (converterForm.target === fmt.key)
                                  ? (_openBlock(), _createElementBlock("span", _hoisted_302))
                                  : _createCommentVNode("v-if", true)
                              ]),
                              _createElementVNode("div", null, [
                                _createElementVNode("div", _hoisted_303, _toDisplayString(fmt.title), 1 /* TEXT */),
                                _createElementVNode("div", _hoisted_304, _toDisplayString(fmt.desc), 1 /* TEXT */)
                              ])
                            ], 10 /* CLASS, PROPS */, _hoisted_299))
                          }), 128 /* KEYED_FRAGMENT */))
                        ])
                      ]),
                      _createCommentVNode(" 3. 高级定制选项开关 "),
                      _createElementVNode("div", _hoisted_305, [
                        _cache[129] || (_cache[129] = _createElementVNode("label", { class: "text-xs font-bold text-white flex items-center gap-2" }, [
                          _createElementVNode("span", { class: "text-cyan-400" }, "3."),
                          _createElementVNode("span", null, "高级转换规则与节点处理")
                        ], -1 /* CACHED */)),
                        _createElementVNode("div", _hoisted_306, [
                          _createCommentVNode(" 智能国旗与重命名 "),
                          _createElementVNode("div", _hoisted_307, [
                            _cache[123] || (_cache[123] = _createElementVNode("div", null, [
                              _createElementVNode("div", { class: "text-xs font-semibold text-white" }, "🏷️ 自动国旗 Emoji"),
                              _createElementVNode("div", { class: "text-[10px] text-slate-500" }, "智能识别地区并规范化节点名")
                            ], -1 /* CACHED */)),
                            _withDirectives(_createElementVNode("input", {
                              type: "checkbox",
                              "onUpdate:modelValue": $event => ((converterForm.emoji) = $event),
                              class: "w-4 h-4 rounded text-cyan-500 focus:ring-0 bg-slate-900 border-slate-700 cursor-pointer"
                            }, null, 8 /* PROPS */, _hoisted_308), [
                              [_vModelCheckbox, converterForm.emoji]
                            ])
                          ]),
                          _createCommentVNode(" UDP 转发 "),
                          _createElementVNode("div", _hoisted_309, [
                            _cache[124] || (_cache[124] = _createElementVNode("div", null, [
                              _createElementVNode("div", { class: "text-xs font-semibold text-white" }, "⚡ 开启 UDP 转发"),
                              _createElementVNode("div", { class: "text-[10px] text-slate-500" }, "确保支持游戏加速与语音通话")
                            ], -1 /* CACHED */)),
                            _withDirectives(_createElementVNode("input", {
                              type: "checkbox",
                              "onUpdate:modelValue": $event => ((converterForm.udp) = $event),
                              class: "w-4 h-4 rounded text-cyan-500 focus:ring-0 bg-slate-900 border-slate-700 cursor-pointer"
                            }, null, 8 /* PROPS */, _hoisted_310), [
                              [_vModelCheckbox, converterForm.udp]
                            ])
                          ]),
                          _createCommentVNode(" 跳过证书验证 "),
                          _createElementVNode("div", _hoisted_311, [
                            _cache[125] || (_cache[125] = _createElementVNode("div", null, [
                              _createElementVNode("div", { class: "text-xs font-semibold text-white" }, "🛡️ 跳过证书验证"),
                              _createElementVNode("div", { class: "text-[10px] text-slate-500" }, "允许自签名或自建 VPS 证书")
                            ], -1 /* CACHED */)),
                            _withDirectives(_createElementVNode("input", {
                              type: "checkbox",
                              "onUpdate:modelValue": $event => ((converterForm.skipCertVerify) = $event),
                              class: "w-4 h-4 rounded text-cyan-500 focus:ring-0 bg-slate-900 border-slate-700 cursor-pointer"
                            }, null, 8 /* PROPS */, _hoisted_312), [
                              [_vModelCheckbox, converterForm.skipCertVerify]
                            ])
                          ]),
                          _createCommentVNode(" 保留流量信息 "),
                          _createElementVNode("div", _hoisted_313, [
                            _cache[126] || (_cache[126] = _createElementVNode("div", null, [
                              _createElementVNode("div", { class: "text-xs font-semibold text-white" }, "📊 透传上游流量与到期"),
                              _createElementVNode("div", { class: "text-[10px] text-slate-500" }, "保留上游 UserInfo 响应头")
                            ], -1 /* CACHED */)),
                            _withDirectives(_createElementVNode("input", {
                              type: "checkbox",
                              "onUpdate:modelValue": $event => ((converterForm.preserveUserInfo) = $event),
                              class: "w-4 h-4 rounded text-cyan-500 focus:ring-0 bg-slate-900 border-slate-700 cursor-pointer"
                            }, null, 8 /* PROPS */, _hoisted_314), [
                              [_vModelCheckbox, converterForm.preserveUserInfo]
                            ])
                          ])
                        ]),
                        _createCommentVNode(" 正则过滤 "),
                        _createElementVNode("div", _hoisted_315, [
                          _createElementVNode("div", null, [
                            _cache[127] || (_cache[127] = _createElementVNode("label", { class: "text-[11px] text-slate-400 block mb-1 font-medium" }, "🔍 包含节点正则 (选填)", -1 /* CACHED */)),
                            _withDirectives(_createElementVNode("input", {
                              "onUpdate:modelValue": $event => ((converterForm.include) = $event),
                              type: "text",
                              placeholder: "如 (香港|日本|US|广港)",
                              class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white font-mono focus:outline-none focus:border-cyan-500"
                            }, null, 8 /* PROPS */, _hoisted_316), [
                              [_vModelText, converterForm.include]
                            ])
                          ]),
                          _createElementVNode("div", null, [
                            _cache[128] || (_cache[128] = _createElementVNode("label", { class: "text-[11px] text-slate-400 block mb-1 font-medium" }, "🚫 排除节点正则 (选填)", -1 /* CACHED */)),
                            _withDirectives(_createElementVNode("input", {
                              "onUpdate:modelValue": $event => ((converterForm.exclude) = $event),
                              type: "text",
                              placeholder: "如 (官网|重置|过期|剩余)",
                              class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white font-mono focus:outline-none focus:border-cyan-500"
                            }, null, 8 /* PROPS */, _hoisted_317), [
                              [_vModelText, converterForm.exclude]
                            ])
                          ])
                        ]),
                        _createElementVNode("div", _hoisted_318, [
                          _createElementVNode("button", {
                            type: "button",
                            onClick: executeConversion,
                            disabled: converting || !converterForm.url,
                            class: "w-full py-3 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 disabled:opacity-50 text-white text-sm font-bold rounded-2xl shadow-xl shadow-cyan-500/20 transition-all flex items-center justify-center gap-2 cursor-pointer"
                          }, [
                            converting
                              ? (_openBlock(), _createElementBlock("span", _hoisted_320, "🔄"))
                              : _createCommentVNode("v-if", true),
                            _createElementVNode("span", null, _toDisplayString(converting ? '正在拉取并极速转换中...' : '🚀 立即生成转换订阅 & 预览结果'), 1 /* TEXT */)
                          ], 8 /* PROPS */, _hoisted_319)
                        ])
                      ])
                    ]),
                    _createCommentVNode(" 右侧：转换结果、订阅直链与一键导入客户端 (5 cols) "),
                    _createElementVNode("div", _hoisted_321, [
                      _createCommentVNode(" 1. 按需转换直链与客户端一键导入卡片 "),
                      _createElementVNode("div", _hoisted_322, [
                        _createElementVNode("div", _hoisted_323, [
                          _cache[130] || (_cache[130] = _createElementVNode("h3", { class: "text-xs font-bold text-white flex items-center gap-2" }, [
                            _createElementVNode("span", null, "🔗 按需转换直链")
                          ], -1 /* CACHED */)),
                          convertResult
                            ? (_openBlock(), _createElementBlock("span", _hoisted_324, _toDisplayString(convertResult.nodesCount) + " 节点转换完成 ", 1 /* TEXT */))
                            : _createCommentVNode("v-if", true)
                        ]),
                        _createCommentVNode(" 直链输入框与复制 "),
                        _createElementVNode("div", null, [
                          _createElementVNode("div", _hoisted_325, [
                            _createElementVNode("input", {
                              value: generatedConvertApiUrl,
                              readonly: "",
                              placeholder: converterDirectUrlEligible ? '转换直链会包含源地址，请作为密码保管' : '完整配置或过长文本仅支持预览与下载',
                              class: "w-full bg-slate-950 border border-slate-800 rounded-xl pl-3 pr-20 py-2.5 text-xs text-cyan-300 font-mono select-all focus:outline-none"
                            }, null, 8 /* PROPS */, _hoisted_326),
                            _createElementVNode("button", {
                              type: "button",
                              onClick: $event => (copyTextToClipboard(generatedConvertApiUrl, '转换直链已复制；该链接包含源地址，请勿公开分享')),
                              disabled: !generatedConvertApiUrl,
                              class: "absolute right-1.5 px-3 py-1.5 bg-slate-800 hover:bg-slate-700 disabled:opacity-40 text-cyan-300 text-xs font-semibold rounded-lg transition-colors cursor-pointer"
                            }, " 复制直链 ", 8 /* PROPS */, _hoisted_327)
                          ])
                        ]),
                        _createCommentVNode(" 客户端一键导入按钮组 "),
                        _createElementVNode("div", _hoisted_328, [
                          _cache[135] || (_cache[135] = _createElementVNode("div", { class: "text-[11px] text-slate-400 font-semibold" }, "🚀 一键唤起客户端导入订阅：", -1 /* CACHED */)),
                          _createElementVNode("div", _hoisted_329, [
                            _createElementVNode("button", {
                              type: "button",
                              onClick: $event => (importConvertedClient('clash')),
                              disabled: !generatedConvertApiUrl,
                              class: "px-2.5 py-2 bg-slate-950 hover:bg-slate-800 disabled:opacity-40 border border-slate-800 rounded-xl text-xs text-slate-200 font-medium flex items-center gap-2 transition-all cursor-pointer"
                            }, [...(_cache[131] || (_cache[131] = [
                              _createElementVNode("span", null, "🌟", -1 /* CACHED */),
                              _createElementVNode("span", null, "导入 Clash / Verge", -1 /* CACHED */)
                            ]))], 8 /* PROPS */, _hoisted_330),
                            _createElementVNode("button", {
                              type: "button",
                              onClick: $event => (importConvertedClient('shadowrocket')),
                              disabled: !generatedConvertApiUrl,
                              class: "px-2.5 py-2 bg-slate-950 hover:bg-slate-800 disabled:opacity-40 border border-slate-800 rounded-xl text-xs text-slate-200 font-medium flex items-center gap-2 transition-all cursor-pointer"
                            }, [...(_cache[132] || (_cache[132] = [
                              _createElementVNode("span", null, "🚀", -1 /* CACHED */),
                              _createElementVNode("span", null, "导入 Shadowrocket", -1 /* CACHED */)
                            ]))], 8 /* PROPS */, _hoisted_331),
                            _createElementVNode("button", {
                              type: "button",
                              onClick: $event => (importConvertedClient('singbox')),
                              disabled: !generatedConvertApiUrl,
                              class: "px-2.5 py-2 bg-slate-950 hover:bg-slate-800 disabled:opacity-40 border border-slate-800 rounded-xl text-xs text-slate-200 font-medium flex items-center gap-2 transition-all cursor-pointer"
                            }, [...(_cache[133] || (_cache[133] = [
                              _createElementVNode("span", null, "📦", -1 /* CACHED */),
                              _createElementVNode("span", null, "导入 Sing-Box", -1 /* CACHED */)
                            ]))], 8 /* PROPS */, _hoisted_332),
                            _createElementVNode("button", {
                              type: "button",
                              onClick: $event => (importConvertedClient('surge')),
                              disabled: !generatedConvertApiUrl,
                              class: "px-2.5 py-2 bg-slate-950 hover:bg-slate-800 disabled:opacity-40 border border-slate-800 rounded-xl text-xs text-slate-200 font-medium flex items-center gap-2 transition-all cursor-pointer"
                            }, [...(_cache[134] || (_cache[134] = [
                              _createElementVNode("span", null, "⚡", -1 /* CACHED */),
                              _createElementVNode("span", null, "导入 Surge", -1 /* CACHED */)
                            ]))], 8 /* PROPS */, _hoisted_333)
                          ])
                        ]),
                        _createCommentVNode(" 转换节点与流量看板 (若有) "),
                        (convertResult && convertResult.userInfo)
                          ? (_openBlock(), _createElementBlock("div", _hoisted_334, [
                              _createElementVNode("div", _hoisted_335, [
                                _cache[136] || (_cache[136] = _createElementVNode("span", null, "📊 聚合流量配额:", -1 /* CACHED */)),
                                _createElementVNode("span", _hoisted_336, _toDisplayString(formatBytes(convertResult.userInfo.total)) + " (已用 " + _toDisplayString(formatBytes(convertResult.userInfo.used)) + ")", 1 /* TEXT */)
                              ]),
                              (convertResult.userInfo.expire)
                                ? (_openBlock(), _createElementBlock("div", _hoisted_337, " ⏳ 最近到期日: " + _toDisplayString(formatDate(new Date(convertResult.userInfo.expire).toISOString())), 1 /* TEXT */))
                                : _createCommentVNode("v-if", true)
                            ]))
                          : _createCommentVNode("v-if", true),
                        _createCommentVNode(" 识别到的地区分布标签 "),
                        (convertResult && convertResult.detectedCountries && convertResult.detectedCountries.length > 0)
                          ? (_openBlock(), _createElementBlock("div", _hoisted_338, [
                              _cache[137] || (_cache[137] = _createElementVNode("span", { class: "text-[11px] text-slate-500 font-medium" }, "📍 识别地区:", -1 /* CACHED */)),
                              (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(convertResult.detectedCountries, (c) => {
                                return (_openBlock(), _createElementBlock("span", {
                                  key: c.label,
                                  class: "text-[10px] bg-slate-950 border border-slate-800 px-2 py-0.5 rounded-lg text-slate-300"
                                }, [
                                  _createTextVNode(_toDisplayString(c.label) + " ", 1 /* TEXT */),
                                  _createElementVNode("span", _hoisted_339, "(" + _toDisplayString(c.count) + ")", 1 /* TEXT */)
                                ]))
                              }), 128 /* KEYED_FRAGMENT */))
                            ]))
                          : _createCommentVNode("v-if", true)
                      ]),
                      _createCommentVNode(" 2. 转换配置源码实时预览与下载 "),
                      _createElementVNode("div", _hoisted_340, [
                        _createElementVNode("div", _hoisted_341, [
                          _cache[140] || (_cache[140] = _createElementVNode("h3", { class: "text-xs font-bold text-white flex items-center gap-2" }, [
                            _createElementVNode("span", null, "💻 转换结果源码预览")
                          ], -1 /* CACHED */)),
                          _createElementVNode("div", _hoisted_342, [
                            _createElementVNode("button", {
                              type: "button",
                              onClick: $event => (copyTextToClipboard(convertResult ? convertResult.content : '', '转换结果源码已复制！')),
                              disabled: !convertResult || !convertResult.content,
                              class: "text-[11px] text-cyan-400 hover:text-cyan-300 disabled:opacity-40 transition-colors cursor-pointer flex items-center gap-1"
                            }, [...(_cache[138] || (_cache[138] = [
                              _createElementVNode("svg", {
                                class: "w-3.5 h-3.5",
                                fill: "none",
                                stroke: "currentColor",
                                viewBox: "0 0 24 24"
                              }, [
                                _createElementVNode("path", {
                                  "stroke-linecap": "round",
                                  "stroke-linejoin": "round",
                                  "stroke-width": "2",
                                  d: "M8 5H6a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2v-1M8 5a2 2 0 002 2h2a2 2 0 002-2M8 5a2 2 0 012-2h2a2 2 0 012 2m0 0h2a2 2 0 012 2v3m2 4H10m0 0l3-3m-3 3l3 3"
                                })
                              ], -1 /* CACHED */),
                              _createElementVNode("span", null, "复制代码", -1 /* CACHED */)
                            ]))], 8 /* PROPS */, _hoisted_343),
                            _createElementVNode("button", {
                              type: "button",
                              onClick: downloadConvertedConfig,
                              disabled: !convertResult || !convertResult.content,
                              class: "px-2.5 py-1 bg-cyan-500/15 hover:bg-cyan-500/25 border border-cyan-500/30 text-cyan-300 disabled:opacity-40 rounded-lg text-[11px] font-semibold transition-all cursor-pointer flex items-center gap-1 shadow-sm"
                            }, [...(_cache[139] || (_cache[139] = [
                              _createElementVNode("svg", {
                                class: "w-3.5 h-3.5",
                                fill: "none",
                                stroke: "currentColor",
                                viewBox: "0 0 24 24"
                              }, [
                                _createElementVNode("path", {
                                  "stroke-linecap": "round",
                                  "stroke-linejoin": "round",
                                  "stroke-width": "2",
                                  d: "M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4"
                                })
                              ], -1 /* CACHED */),
                              _createElementVNode("span", null, "下载离线配置文件", -1 /* CACHED */)
                            ]))], 8 /* PROPS */, _hoisted_344)
                          ])
                        ]),
                        _createElementVNode("div", _hoisted_345, _toDisplayString(convertResult ? convertResult.content : '请在左侧输入源链接并点击「立即生成转换订阅」查看配置源码...'), 1 /* TEXT */),
                        _createCommentVNode(" 离线脱网导入指南小贴士 "),
                        _cache[141] || (_cache[141] = _createStaticVNode("<div class=\"bg-slate-950/80 border border-slate-800/90 rounded-2xl p-3 text-xs text-slate-400 space-y-1.5\"><div class=\"flex items-center gap-1.5 text-cyan-300 font-semibold text-[11px]\"><span>💡</span><span>本地文件导入：</span></div><p class=\"text-[11px] text-slate-400 leading-relaxed\"> 点击右上角 <strong class=\"text-white\">「下载离线配置文件」</strong> 可将包含全部节点与分流规则的完整配置（<span class=\"font-mono text-cyan-400\">.yaml / .json / .conf / .txt</span>）保存到本地。 </p><p class=\"text-[11px] text-slate-500 leading-relaxed\"> 在各客户端（Clash / Sing-Box / Surge / QuanX）中选择 <strong class=\"text-slate-300\">「从本地文件导入 (Import from File)」</strong>。已下载文件不依赖 SubHub 在线，但节点凭据、上游规则和可用性仍可能变化，需要重新生成后再导入。 </p></div>", 1))
                      ])
                    ])
                  ])
                ], 512 /* NEED_PATCH */), [
                  [_vShow, activeTab === 'converter']
                ]),
                _createCommentVNode(" ========================================== "),
                _createCommentVNode(" Tab 1: GUI 规则可视化模式 "),
                _createCommentVNode(" ========================================== "),
                _withDirectives(_createElementVNode("div", _hoisted_346, [
                  _createCommentVNode(" 云端模式：纯规则分流与 JS 覆写直链横幅 (仅用规则分流场景) "),
                  (storageMode === 'cloud' && !currentUser.isGuest)
                    ? (_openBlock(), _createElementBlock("div", _hoisted_347, [
                        _cache[143] || (_cache[143] = _createStaticVNode("<div class=\"flex flex-col sm:flex-row sm:items-center justify-between gap-3\"><div class=\"flex items-center gap-3\"><div class=\"w-9 h-9 rounded-xl bg-purple-500/10 border border-purple-500/25 flex items-center justify-center text-purple-400 shrink-0 text-base\"> ⚡ </div><div><div class=\"flex items-center gap-2\"><span class=\"text-sm font-bold text-white\">纯规则分流 / 预处理覆写脚本链接 (Rules &amp; Script Override)</span><span class=\"text-[10px] bg-purple-500/15 text-purple-300 px-2 py-0.5 rounded-full border border-purple-500/30 font-medium\">Clash Verge Rev / Mihomo / CFW</span></div><p class=\"text-xs text-slate-400 mt-0.5\"> 不想更换原有机场订阅？直接将此链接填入客户端「扩展脚本 / Script」，即可无侵入注入当前配置的全部策略组、DNS 与分流规则。 </p></div></div></div>", 1)),
                        _createCommentVNode(" 链接展示与一键复制 "),
                        _createElementVNode("div", _hoisted_348, [
                          _createElementVNode("div", _hoisted_349, _toDisplayString(rulesJsUrl), 1 /* TEXT */),
                          _createElementVNode("div", _hoisted_350, [
                            _createElementVNode("button", {
                              onClick: copyRulesJsUrl,
                              class: "px-4 py-2 bg-gradient-to-r from-purple-600 to-indigo-600 hover:from-purple-500 hover:to-indigo-500 text-white rounded-xl text-xs font-semibold shadow-lg shadow-purple-500/20 transition-all flex items-center justify-center gap-1.5 cursor-pointer"
                            }, [...(_cache[142] || (_cache[142] = [
                              _createElementVNode("svg", {
                                class: "w-3.5 h-3.5",
                                fill: "none",
                                stroke: "currentColor",
                                viewBox: "0 0 24 24"
                              }, [
                                _createElementVNode("path", {
                                  "stroke-linecap": "round",
                                  "stroke-linejoin": "round",
                                  "stroke-width": "2",
                                  d: "M8 5H6a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2v-1M8 5a2 2 0 002 2h2a2 2 0 002-2M8 5a2 2 0 012-2h2a2 2 0 012 2m0 0h2a2 2 0 012 2v3m2 4H10m0 0l3-3m-3 3l3 3"
                                })
                              ], -1 /* CACHED */),
                              _createElementVNode("span", null, "复制规则脚本直链", -1 /* CACHED */)
                            ]))], 8 /* PROPS */, _hoisted_351),
                            _createElementVNode("button", {
                              onClick: $event => (activeTab = 'clients'),
                              class: "px-3 py-2 bg-slate-900 hover:bg-slate-800 text-slate-300 hover:text-white border border-slate-800 rounded-xl text-xs transition-colors cursor-pointer"
                            }, " 客户端配置指南 → ", 8 /* PROPS */, _hoisted_352)
                          ])
                        ])
                      ]))
                    : (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
                        _createCommentVNode(" 浏览器本地模式：配置仅在浏览器持久化，服务端瞬时处理 "),
                        _createElementVNode("div", _hoisted_353, [
                          _createElementVNode("div", _hoisted_354, [
                            _cache[145] || (_cache[145] = _createStaticVNode("<div class=\"flex items-center gap-3\"><div class=\"w-9 h-9 rounded-xl bg-purple-500/20 border border-purple-500/30 flex items-center justify-center text-purple-300 shrink-0 text-base\"> 🛡️ </div><div><div class=\"flex items-center gap-2\"><span class=\"text-sm font-bold text-white\">浏览器本地规则工作台</span><span class=\"text-[10px] bg-purple-500/20 text-purple-300 px-2 py-0.5 rounded-full border border-purple-500/30 font-medium\">配置仅在浏览器持久化</span></div><p class=\"text-xs text-slate-400 mt-0.5\"> 当前配置只在本浏览器持久化。生成文件时配置会临时提交到当前 SubHub 服务端处理，但不会写入用户配置文件；本地模式不提供订阅直链。 </p></div></div>", 1)),
                            _createElementVNode("div", _hoisted_355, [
                              _createElementVNode("button", {
                                onClick: $event => (downloadLocalCompiled('js')),
                                disabled: !!compilingLocalTarget,
                                class: "px-4 py-2 bg-gradient-to-r from-purple-600 to-indigo-600 hover:from-purple-500 hover:to-indigo-500 text-white rounded-xl text-xs font-semibold shadow-lg shadow-purple-500/20 transition-all flex items-center justify-center gap-1.5 cursor-pointer whitespace-nowrap"
                              }, [...(_cache[144] || (_cache[144] = [
                                _createElementVNode("svg", {
                                  class: "w-3.5 h-3.5",
                                  fill: "none",
                                  stroke: "currentColor",
                                  viewBox: "0 0 24 24"
                                }, [
                                  _createElementVNode("path", {
                                    "stroke-linecap": "round",
                                    "stroke-linejoin": "round",
                                    "stroke-width": "2",
                                    d: "M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4"
                                  })
                                ], -1 /* CACHED */),
                                _createElementVNode("span", null, "📥 下载 JS 覆写脚本", -1 /* CACHED */)
                              ]))], 8 /* PROPS */, _hoisted_356),
                              _createElementVNode("button", {
                                onClick: $event => (activeTab = 'clients'),
                                class: "px-3 py-2 bg-slate-900 hover:bg-slate-800 text-slate-300 hover:text-white border border-slate-800 rounded-xl text-xs transition-colors cursor-pointer whitespace-nowrap"
                              }, " 📥 导出各客户端配置 → ", 8 /* PROPS */, _hoisted_357)
                            ])
                          ])
                        ])
                      ], 2112 /* STABLE_FRAGMENT, DEV_ROOT_FRAGMENT */)),
                  _createCommentVNode(" 模式说明与全局策略 "),
                  _createElementVNode("div", _hoisted_358, [
                    _createElementVNode("div", _hoisted_359, [
                      _cache[147] || (_cache[147] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1.5 font-medium" }, "未匹配流量兜底策略 (Fallback)", -1 /* CACHED */)),
                      _withDirectives(_createElementVNode("select", {
                        "onUpdate:modelValue": $event => ((config.fallbackRule) = $event),
                        onChange: markDirty,
                        class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white focus:outline-none focus:border-cyan-500"
                      }, [...(_cache[146] || (_cache[146] = [
                        _createElementVNode("option", { value: "DIRECT" }, "🌟 MATCH, DIRECT (直连兜底)", -1 /* CACHED */),
                        _createElementVNode("option", { value: "PROXY" }, "⚠️ MATCH, Proxy (代理兜底)", -1 /* CACHED */)
                      ]))], 40 /* PROPS, NEED_HYDRATION */, _hoisted_360), [
                        [_vModelSelect, config.fallbackRule]
                      ])
                    ]),
                    _createElementVNode("div", _hoisted_361, [
                      _cache[148] || (_cache[148] = _createElementVNode("div", null, [
                        _createElementVNode("div", { class: "text-sm font-semibold text-white" }, "中国域名库 (GEOSITE, cn)"),
                        _createElementVNode("div", { class: "text-xs text-slate-400 mt-0.5" }, "自动直连国内主流网站与服务")
                      ], -1 /* CACHED */)),
                      _withDirectives(_createElementVNode("input", {
                        type: "checkbox",
                        "onUpdate:modelValue": $event => ((config.enableGeoSiteCn) = $event),
                        onChange: markDirty,
                        class: "w-5 h-5 accent-cyan-500 rounded cursor-pointer"
                      }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_362), [
                        [_vModelCheckbox, config.enableGeoSiteCn]
                      ])
                    ]),
                    _createElementVNode("div", _hoisted_363, [
                      _cache[149] || (_cache[149] = _createElementVNode("div", null, [
                        _createElementVNode("div", { class: "text-sm font-semibold text-white" }, "中国 IP 库 (GEOIP, CN)"),
                        _createElementVNode("div", { class: "text-xs text-slate-400 mt-0.5" }, "自动直连大陆物理机房 IP 列表")
                      ], -1 /* CACHED */)),
                      _withDirectives(_createElementVNode("input", {
                        type: "checkbox",
                        "onUpdate:modelValue": $event => ((config.enableGeoIpCn) = $event),
                        onChange: markDirty,
                        class: "w-5 h-5 accent-cyan-500 rounded cursor-pointer"
                      }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_364), [
                        [_vModelCheckbox, config.enableGeoIpCn]
                      ])
                    ]),
                    _createElementVNode("div", _hoisted_365, [
                      _cache[150] || (_cache[150] = _createElementVNode("div", null, [
                        _createElementVNode("div", { class: "text-sm font-semibold text-white flex items-center gap-1.5" }, [
                          _createElementVNode("span", null, "Loyalsoldier 规则库"),
                          _createElementVNode("span", { class: "text-[10px] bg-emerald-500/10 text-emerald-400 px-1.5 py-0.2 rounded font-normal" }, "极速 CDN")
                        ]),
                        _createElementVNode("div", { class: "text-xs text-slate-400 mt-0.5" }, "GFW、代理、直连、广告完整规则库")
                      ], -1 /* CACHED */)),
                      _withDirectives(_createElementVNode("input", {
                        type: "checkbox",
                        "onUpdate:modelValue": $event => ((config.enableLoyalsoldier) = $event),
                        onChange: markDirty,
                        class: "w-5 h-5 accent-cyan-500 rounded cursor-pointer"
                      }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_366), [
                        [_vModelCheckbox, config.enableLoyalsoldier]
                      ])
                    ])
                  ]),
                  _createCommentVNode(" 目标客户端平台与自适应分流 "),
                  _createElementVNode("div", _hoisted_367, [
                    _createElementVNode("div", _hoisted_368, [
                      _cache[152] || (_cache[152] = _createElementVNode("div", { class: "flex items-center gap-3.5" }, [
                        _createElementVNode("div", { class: "w-10 h-10 rounded-2xl bg-cyan-500/10 border border-cyan-500/25 flex items-center justify-center text-cyan-400 shrink-0 text-lg" }, " 📱 "),
                        _createElementVNode("div", null, [
                          _createElementVNode("h3", { class: "text-sm font-bold text-white leading-normal" }, "目标客户端平台与多端自适应分流"),
                          _createElementVNode("p", { class: "text-xs text-slate-400 mt-0.5 leading-normal" }, "支持多选/单选目标平台；移动端（iOS/Android）将自动过滤不支持的 PROCESS-NAME 进程规则")
                        ])
                      ], -1 /* CACHED */)),
                      _createElementVNode("div", _hoisted_369, [
                        _withDirectives(_createElementVNode("input", {
                          type: "checkbox",
                          id: "autoPlatform",
                          "onUpdate:modelValue": $event => ((config.enableAutoPlatformDetect) = $event),
                          onChange: markDirty,
                          class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_370), [
                          [_vModelCheckbox, config.enableAutoPlatformDetect]
                        ]),
                        _cache[151] || (_cache[151] = _createElementVNode("label", {
                          for: "autoPlatform",
                          class: "text-xs text-slate-300 font-medium cursor-pointer"
                        }, "根据请求 UA 自动适配", -1 /* CACHED */))
                      ])
                    ]),
                    _createElementVNode("div", _hoisted_371, [
                      _createElementVNode("label", _hoisted_372, [
                        _withDirectives(_createElementVNode("input", {
                          type: "checkbox",
                          value: "macos",
                          "onUpdate:modelValue": $event => ((config.targetPlatforms) = $event),
                          onChange: markDirty,
                          class: "w-4 h-4 accent-cyan-500 rounded"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_373), [
                          [_vModelCheckbox, config.targetPlatforms]
                        ]),
                        _cache[153] || (_cache[153] = _createElementVNode("span", { class: "text-xs font-semibold text-white" }, "🍎 macOS", -1 /* CACHED */))
                      ]),
                      _createElementVNode("label", _hoisted_374, [
                        _withDirectives(_createElementVNode("input", {
                          type: "checkbox",
                          value: "windows",
                          "onUpdate:modelValue": $event => ((config.targetPlatforms) = $event),
                          onChange: markDirty,
                          class: "w-4 h-4 accent-cyan-500 rounded"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_375), [
                          [_vModelCheckbox, config.targetPlatforms]
                        ]),
                        _cache[154] || (_cache[154] = _createElementVNode("span", { class: "text-xs font-semibold text-white" }, "🪟 Windows", -1 /* CACHED */))
                      ]),
                      _createElementVNode("label", _hoisted_376, [
                        _withDirectives(_createElementVNode("input", {
                          type: "checkbox",
                          value: "ios",
                          "onUpdate:modelValue": $event => ((config.targetPlatforms) = $event),
                          onChange: markDirty,
                          class: "w-4 h-4 accent-cyan-500 rounded"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_377), [
                          [_vModelCheckbox, config.targetPlatforms]
                        ]),
                        _cache[155] || (_cache[155] = _createElementVNode("span", { class: "text-xs font-semibold text-white" }, "📱 iOS / Stash", -1 /* CACHED */))
                      ]),
                      _createElementVNode("label", _hoisted_378, [
                        _withDirectives(_createElementVNode("input", {
                          type: "checkbox",
                          value: "android",
                          "onUpdate:modelValue": $event => ((config.targetPlatforms) = $event),
                          onChange: markDirty,
                          class: "w-4 h-4 accent-cyan-500 rounded"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_379), [
                          [_vModelCheckbox, config.targetPlatforms]
                        ]),
                        _cache[156] || (_cache[156] = _createElementVNode("span", { class: "text-xs font-semibold text-white" }, "🤖 Android", -1 /* CACHED */))
                      ])
                    ])
                  ]),
                  _createCommentVNode(" 🎯 场景化专属分流策略组 (NEW!) "),
                  _createElementVNode("div", _hoisted_380, [
                    _cache[163] || (_cache[163] = _createStaticVNode("<div class=\"flex items-center justify-between gap-3 pb-4 border-b border-slate-800/80\"><div class=\"flex items-center gap-3.5\"><div class=\"w-10 h-10 rounded-2xl bg-purple-500/10 border border-purple-500/25 flex items-center justify-center text-purple-400 shrink-0 text-lg\"> 🎯 </div><div><h3 class=\"text-sm font-bold text-white leading-normal\">场景化专属分流策略组 (AI / 流媒体 / Telegram / 游戏等)</h3><p class=\"text-xs text-slate-400 mt-0.5 leading-normal\">为常用应用场景生成独立策略组，支持在客户端内对不同业务单独指定节点或自动优选</p></div></div></div>", 1)),
                    _createElementVNode("div", _hoisted_381, [
                      _createCommentVNode(" 1. AI 专线 "),
                      _createElementVNode("div", _hoisted_382, [
                        _cache[157] || (_cache[157] = _createElementVNode("div", null, [
                          _createElementVNode("div", { class: "text-xs font-semibold text-white flex items-center gap-1.5" }, [
                            _createElementVNode("span", null, "🤖 AI 专线"),
                            _createElementVNode("span", { class: "text-[10px] bg-cyan-500/10 text-cyan-400 px-1.5 py-0.2 rounded font-normal" }, "ChatGPT / Claude")
                          ]),
                          _createElementVNode("div", { class: "text-[10px] text-slate-400 mt-0.5" }, "OpenAI, Claude, Gemini, Copilot")
                        ], -1 /* CACHED */)),
                        _withDirectives(_createElementVNode("input", {
                          type: "checkbox",
                          "onUpdate:modelValue": $event => ((config.enableAiGroup) = $event),
                          onChange: markDirty,
                          class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_383), [
                          [_vModelCheckbox, config.enableAiGroup]
                        ])
                      ]),
                      _createCommentVNode(" 2. 国际流媒体 "),
                      _createElementVNode("div", _hoisted_384, [
                        _cache[158] || (_cache[158] = _createElementVNode("div", null, [
                          _createElementVNode("div", { class: "text-xs font-semibold text-white flex items-center gap-1.5" }, [
                            _createElementVNode("span", null, "🎬 国际流媒体"),
                            _createElementVNode("span", { class: "text-[10px] bg-rose-500/10 text-rose-400 px-1.5 py-0.2 rounded font-normal" }, "YouTube / Netflix")
                          ]),
                          _createElementVNode("div", { class: "text-[10px] text-slate-400 mt-0.5" }, "YouTube, Netflix, Disney+, Spotify")
                        ], -1 /* CACHED */)),
                        _withDirectives(_createElementVNode("input", {
                          type: "checkbox",
                          "onUpdate:modelValue": $event => ((config.enableMediaGroup) = $event),
                          onChange: markDirty,
                          class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_385), [
                          [_vModelCheckbox, config.enableMediaGroup]
                        ])
                      ]),
                      _createCommentVNode(" 3. Telegram "),
                      _createElementVNode("div", _hoisted_386, [
                        _cache[159] || (_cache[159] = _createElementVNode("div", null, [
                          _createElementVNode("div", { class: "text-xs font-semibold text-white flex items-center gap-1.5" }, [
                            _createElementVNode("span", null, "📲 Telegram 消息"),
                            _createElementVNode("span", { class: "text-[10px] bg-blue-500/10 text-blue-400 px-1.5 py-0.2 rounded font-normal" }, "官方专用段")
                          ]),
                          _createElementVNode("div", { class: "text-[10px] text-slate-400 mt-0.5" }, "Telegram 域名与官方专用 IP 段")
                        ], -1 /* CACHED */)),
                        _withDirectives(_createElementVNode("input", {
                          type: "checkbox",
                          "onUpdate:modelValue": $event => ((config.enableTelegramGroup) = $event),
                          onChange: markDirty,
                          class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_387), [
                          [_vModelCheckbox, config.enableTelegramGroup]
                        ])
                      ]),
                      _createCommentVNode(" 4. 游戏平台 "),
                      _createElementVNode("div", _hoisted_388, [
                        _cache[160] || (_cache[160] = _createElementVNode("div", null, [
                          _createElementVNode("div", { class: "text-xs font-semibold text-white flex items-center gap-1.5" }, [
                            _createElementVNode("span", null, "🎮 游戏平台"),
                            _createElementVNode("span", { class: "text-[10px] bg-emerald-500/10 text-emerald-400 px-1.5 py-0.2 rounded font-normal" }, "Steam / Epic")
                          ]),
                          _createElementVNode("div", { class: "text-[10px] text-slate-400 mt-0.5" }, "Steam, Epic, EA, Riot, PSN (默认直连)")
                        ], -1 /* CACHED */)),
                        _withDirectives(_createElementVNode("input", {
                          type: "checkbox",
                          "onUpdate:modelValue": $event => ((config.enableGameGroup) = $event),
                          onChange: markDirty,
                          class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_389), [
                          [_vModelCheckbox, config.enableGameGroup]
                        ])
                      ]),
                      _createCommentVNode(" 5. Apple / 微软 "),
                      _createElementVNode("div", _hoisted_390, [
                        _cache[161] || (_cache[161] = _createElementVNode("div", null, [
                          _createElementVNode("div", { class: "text-xs font-semibold text-white flex items-center gap-1.5" }, [
                            _createElementVNode("span", null, "🍎 Apple / 微软"),
                            _createElementVNode("span", { class: "text-[10px] bg-purple-500/10 text-purple-400 px-1.5 py-0.2 rounded font-normal" }, "App Store / 更新")
                          ]),
                          _createElementVNode("div", { class: "text-[10px] text-slate-400 mt-0.5" }, "Apple, iCloud, Windows Update, GitHub")
                        ], -1 /* CACHED */)),
                        _withDirectives(_createElementVNode("input", {
                          type: "checkbox",
                          "onUpdate:modelValue": $event => ((config.enableAppleGroup) = $event),
                          onChange: markDirty,
                          class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_391), [
                          [_vModelCheckbox, config.enableAppleGroup]
                        ])
                      ]),
                      _createCommentVNode(" 6. 广告与隐私拦截 "),
                      _createElementVNode("div", _hoisted_392, [
                        _cache[162] || (_cache[162] = _createElementVNode("div", null, [
                          _createElementVNode("div", { class: "text-xs font-semibold text-white flex items-center gap-1.5" }, [
                            _createElementVNode("span", null, "🛑 广告拦截"),
                            _createElementVNode("span", { class: "text-[10px] bg-amber-500/10 text-amber-400 px-1.5 py-0.2 rounded font-normal" }, "REJECT 阻断")
                          ]),
                          _createElementVNode("div", { class: "text-[10px] text-slate-400 mt-0.5" }, "国内外常见广告与数据遥测")
                        ], -1 /* CACHED */)),
                        _withDirectives(_createElementVNode("input", {
                          type: "checkbox",
                          "onUpdate:modelValue": $event => ((config.enableAdBlock) = $event),
                          onChange: markDirty,
                          class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                        }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_393), [
                          [_vModelCheckbox, config.enableAdBlock]
                        ])
                      ])
                    ])
                  ]),
                  _createCommentVNode(" 核心加速与调优折叠卡片 "),
                  _createElementVNode("div", _hoisted_394, [
                    _createElementVNode("div", {
                      class: "flex items-center justify-between cursor-pointer",
                      onClick: $event => (showCoreConfig = !showCoreConfig)
                    }, [
                      _cache[165] || (_cache[165] = _createElementVNode("div", { class: "flex items-center gap-3.5" }, [
                        _createElementVNode("div", { class: "w-10 h-10 rounded-2xl bg-amber-500/10 border border-amber-500/25 flex items-center justify-center text-amber-400 shrink-0 text-lg" }, " ⚡ "),
                        _createElementVNode("div", null, [
                          _createElementVNode("h3", { class: "text-sm font-bold text-white leading-normal" }, "Mihomo / Clash 内核调优与网络加速"),
                          _createElementVNode("p", { class: "text-xs text-slate-400 mt-0.5 leading-normal" }, "Sniffer 域名嗅探、TCP 并发握手、IP 规则 no-resolve 与策略组智能匹配")
                        ])
                      ], -1 /* CACHED */)),
                      _createElementVNode("button", _hoisted_396, [
                        _createElementVNode("span", null, _toDisplayString(showCoreConfig ? '收起' : '展开设置'), 1 /* TEXT */),
                        (_openBlock(), _createElementBlock("svg", {
                          class: _normalizeClass(["w-4 h-4 transform transition-transform", showCoreConfig ? 'rotate-180' : '']),
                          fill: "none",
                          stroke: "currentColor",
                          viewBox: "0 0 24 24"
                        }, [...(_cache[164] || (_cache[164] = [
                          _createElementVNode("path", {
                            "stroke-linecap": "round",
                            "stroke-linejoin": "round",
                            "stroke-width": "2",
                            d: "M19 9l-7 7-7-7"
                          }, null, -1 /* CACHED */)
                        ]))], 2 /* CLASS */))
                      ])
                    ], 8 /* PROPS */, _hoisted_395),
                    _withDirectives(_createElementVNode("div", _hoisted_397, [
                      _createCommentVNode(" 自定义策略组名与 Sniffer "),
                      _createElementVNode("div", _hoisted_398, [
                        _createElementVNode("div", _hoisted_399, [
                          _cache[166] || (_cache[166] = _createElementVNode("label", { class: "text-xs font-semibold text-slate-300 block mb-1" }, "主代理策略组名称 (Proxy Group)", -1 /* CACHED */)),
                          _withDirectives(_createElementVNode("input", {
                            "onUpdate:modelValue": $event => ((config.customProxyGroupName) = $event),
                            onInput: markDirty,
                            placeholder: "留空则自动智能识别（如 节点选择/PROXY/🚀 等）",
                            class: "w-full bg-slate-900 border border-slate-700/80 rounded-lg px-3 py-1.5 text-xs text-white placeholder-slate-500 focus:outline-none focus:border-cyan-500 font-mono"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_400), [
                            [_vModelText, config.customProxyGroupName]
                          ]),
                          _cache[167] || (_cache[167] = _createElementVNode("p", { class: "text-[11px] text-slate-500 mt-1" }, "如留空，系统将优先自动匹配“节点选择 / 手动选择 / PROXY”等策略组名称。", -1 /* CACHED */))
                        ]),
                        _createElementVNode("div", _hoisted_401, [
                          _cache[168] || (_cache[168] = _createElementVNode("div", null, [
                            _createElementVNode("div", { class: "text-xs font-semibold text-white" }, "开启域名嗅探 (Sniffer)"),
                            _createElementVNode("div", { class: "text-[11px] text-slate-400 mt-0.5" }, "自动嗅探 TLS/HTTP 流量真实 SNI 域名，精准分流直连 IP")
                          ], -1 /* CACHED */)),
                          _withDirectives(_createElementVNode("input", {
                            type: "checkbox",
                            "onUpdate:modelValue": $event => ((config.enableSniffer) = $event),
                            onChange: markDirty,
                            class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_402), [
                            [_vModelCheckbox, config.enableSniffer]
                          ])
                        ])
                      ]),
                      _createCommentVNode(" 4个加速调优开关 "),
                      _createElementVNode("div", _hoisted_403, [
                        _createElementVNode("div", _hoisted_404, [
                          _cache[169] || (_cache[169] = _createElementVNode("div", null, [
                            _createElementVNode("div", { class: "text-xs font-semibold text-white" }, "TCP 并发握手"),
                            _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "tcp-concurrent 降低延迟")
                          ], -1 /* CACHED */)),
                          _withDirectives(_createElementVNode("input", {
                            type: "checkbox",
                            "onUpdate:modelValue": $event => ((config.enableTcpConcurrent) = $event),
                            onChange: markDirty,
                            class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_405), [
                            [_vModelCheckbox, config.enableTcpConcurrent]
                          ])
                        ]),
                        _createElementVNode("div", _hoisted_406, [
                          _cache[170] || (_cache[170] = _createElementVNode("div", null, [
                            _createElementVNode("div", { class: "text-xs font-semibold text-white" }, "IP no-resolve"),
                            _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "避免域名触发逆向 DNS")
                          ], -1 /* CACHED */)),
                          _withDirectives(_createElementVNode("input", {
                            type: "checkbox",
                            "onUpdate:modelValue": $event => ((config.enableNoResolve) = $event),
                            onChange: markDirty,
                            class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_407), [
                            [_vModelCheckbox, config.enableNoResolve]
                          ])
                        ]),
                        _createElementVNode("div", _hoisted_408, [
                          _cache[171] || (_cache[171] = _createElementVNode("div", null, [
                            _createElementVNode("div", { class: "text-xs font-semibold text-white" }, "统一 RTT 测速"),
                            _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "unified-delay 真实延迟")
                          ], -1 /* CACHED */)),
                          _withDirectives(_createElementVNode("input", {
                            type: "checkbox",
                            "onUpdate:modelValue": $event => ((config.enableUnifiedDelay) = $event),
                            onChange: markDirty,
                            class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_409), [
                            [_vModelCheckbox, config.enableUnifiedDelay]
                          ])
                        ]),
                        _createElementVNode("div", _hoisted_410, [
                          _cache[172] || (_cache[172] = _createElementVNode("div", null, [
                            _createElementVNode("div", { class: "text-xs font-semibold text-white" }, "严格进程匹配"),
                            _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "strict 模式防进程逃逸")
                          ], -1 /* CACHED */)),
                          _withDirectives(_createElementVNode("input", {
                            type: "checkbox",
                            "onUpdate:modelValue": $event => ((config.enableProcessStrict) = $event),
                            onChange: markDirty,
                            class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer"
                          }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_411), [
                            [_vModelCheckbox, config.enableProcessStrict]
                          ])
                        ])
                      ])
                    ], 512 /* NEED_PATCH */), [
                      [_vShow, showCoreConfig]
                    ])
                  ]),
                  _createCommentVNode(" DNS 配置折叠卡片 "),
                  _createElementVNode("div", _hoisted_412, [
                    _createElementVNode("div", {
                      class: "flex items-center justify-between cursor-pointer",
                      onClick: $event => (showDnsConfig = !showDnsConfig)
                    }, [
                      _cache[174] || (_cache[174] = _createElementVNode("div", { class: "flex items-center gap-3.5" }, [
                        _createElementVNode("div", { class: "w-10 h-10 rounded-2xl bg-cyan-500/10 border border-cyan-500/25 flex items-center justify-center text-cyan-400 shrink-0 text-lg" }, " 🌐 "),
                        _createElementVNode("div", null, [
                          _createElementVNode("h3", { class: "text-sm font-bold text-white leading-normal" }, "上游 DNS 高级配置"),
                          _createElementVNode("p", { class: "text-xs text-slate-400 mt-0.5 leading-normal" }, "国内常规 DNS 与境外加密 DoH 节点设置")
                        ])
                      ], -1 /* CACHED */)),
                      _createElementVNode("button", _hoisted_414, [
                        _createElementVNode("span", null, _toDisplayString(showDnsConfig ? '收起' : '展开编辑'), 1 /* TEXT */),
                        (_openBlock(), _createElementBlock("svg", {
                          class: _normalizeClass(["w-4 h-4 transform transition-transform", showDnsConfig ? 'rotate-180' : '']),
                          fill: "none",
                          stroke: "currentColor",
                          viewBox: "0 0 24 24"
                        }, [...(_cache[173] || (_cache[173] = [
                          _createElementVNode("path", {
                            "stroke-linecap": "round",
                            "stroke-linejoin": "round",
                            "stroke-width": "2",
                            d: "M19 9l-7 7-7-7"
                          }, null, -1 /* CACHED */)
                        ]))], 2 /* CLASS */))
                      ])
                    ], 8 /* PROPS */, _hoisted_413),
                    _withDirectives(_createElementVNode("div", _hoisted_415, [
                      _createVNode(_component_rule_section_card, {
                        title: "国内 DNS (nameserver)",
                        placeholder: "输入 DNS 如 223.5.5.5 / 119.29.29.29",
                        items: config.nameservers,
                        "rule-type": "general",
                        "badge-color": "bg-cyan-500/10 text-cyan-300 border-cyan-500/20",
                        onChange: markDirty
                      }, null, 8 /* PROPS */, ["items", "onChange"]),
                      _createVNode(_component_rule_section_card, {
                        title: "境外加密 DNS (fallback)",
                        placeholder: "输入 DoH/DNS 如 https://1.1.1.1/dns-query",
                        items: config.fallbackDns,
                        "rule-type": "general",
                        "badge-color": "bg-blue-500/10 text-blue-300 border-blue-500/20",
                        onChange: markDirty
                      }, null, 8 /* PROPS */, ["items", "onChange"])
                    ], 512 /* NEED_PATCH */), [
                      [_vShow, showDnsConfig]
                    ])
                  ]),
                  _createCommentVNode(" ==================================================== "),
                  _createCommentVNode(" 核心规则网格 (带分类 Sub-Tab 切换) "),
                  _createCommentVNode(" ==================================================== "),
                  _createElementVNode("div", _hoisted_416, [
                    _createCommentVNode(" 强制代理 (Force Proxy) "),
                    _createElementVNode("div", _hoisted_417, [
                      _createElementVNode("div", _hoisted_418, [
                        _cache[175] || (_cache[175] = _createElementVNode("div", { class: "flex items-center gap-2" }, [
                          _createElementVNode("span", { class: "w-2.5 h-2.5 rounded-full bg-rose-500 animate-pulse" }),
                          _createElementVNode("h2", { class: "text-base font-bold text-white" }, "强制走代理 (Force Proxy)")
                        ], -1 /* CACHED */)),
                        _createElementVNode("span", _hoisted_419, " 共 " + _toDisplayString((config.proxyDomains || []).length + (config.proxyKeywords || []).length + (config.proxyIps || []).length + (config.proxyProcesses || []).length) + " 条 ", 1 /* TEXT */)
                      ]),
                      _createCommentVNode(" 代理规则分类切换 Tab 胶囊 "),
                      _createElementVNode("div", _hoisted_420, [
                        _createElementVNode("button", {
                          onClick: $event => (proxyTab = 'domain'),
                          class: _normalizeClass([proxyTab === 'domain' ? 'bg-rose-500 text-slate-950 font-bold shadow-sm' : 'text-slate-400 hover:text-white', "py-1.5 rounded-lg transition-all text-center flex items-center justify-center gap-1 cursor-pointer"])
                        }, [
                          _cache[176] || (_cache[176] = _createElementVNode("span", null, "🌐 域名", -1 /* CACHED */)),
                          _createElementVNode("span", _hoisted_422, "(" + _toDisplayString((config.proxyDomains || []).length) + ")", 1 /* TEXT */)
                        ], 10 /* CLASS, PROPS */, _hoisted_421),
                        _createElementVNode("button", {
                          onClick: $event => (proxyTab = 'keyword'),
                          class: _normalizeClass([proxyTab === 'keyword' ? 'bg-rose-500 text-slate-950 font-bold shadow-sm' : 'text-slate-400 hover:text-white', "py-1.5 rounded-lg transition-all text-center flex items-center justify-center gap-1 cursor-pointer"])
                        }, [
                          _cache[177] || (_cache[177] = _createElementVNode("span", null, "🔍 关键词", -1 /* CACHED */)),
                          _createElementVNode("span", _hoisted_424, "(" + _toDisplayString((config.proxyKeywords || []).length) + ")", 1 /* TEXT */)
                        ], 10 /* CLASS, PROPS */, _hoisted_423),
                        _createElementVNode("button", {
                          onClick: $event => (proxyTab = 'ip'),
                          class: _normalizeClass([proxyTab === 'ip' ? 'bg-rose-500 text-slate-950 font-bold shadow-sm' : 'text-slate-400 hover:text-white', "py-1.5 rounded-lg transition-all text-center flex items-center justify-center gap-1 cursor-pointer"])
                        }, [
                          _cache[178] || (_cache[178] = _createElementVNode("span", null, "🔢 IP段", -1 /* CACHED */)),
                          _createElementVNode("span", _hoisted_426, "(" + _toDisplayString((config.proxyIps || []).length) + ")", 1 /* TEXT */)
                        ], 10 /* CLASS, PROPS */, _hoisted_425),
                        _createElementVNode("button", {
                          onClick: $event => (proxyTab = 'process'),
                          class: _normalizeClass([proxyTab === 'process' ? 'bg-rose-500 text-slate-950 font-bold shadow-sm' : 'text-slate-400 hover:text-white', "py-1.5 rounded-lg transition-all text-center flex items-center justify-center gap-1 cursor-pointer"])
                        }, [
                          _cache[179] || (_cache[179] = _createElementVNode("span", null, "💻 进程名", -1 /* CACHED */)),
                          _createElementVNode("span", _hoisted_428, "(" + _toDisplayString((config.proxyProcesses || []).length) + ")", 1 /* TEXT */)
                        ], 10 /* CLASS, PROPS */, _hoisted_427)
                      ]),
                      _createCommentVNode(" 代理域名 "),
                      _withDirectives(_createElementVNode("div", null, [
                        _createVNode(_component_rule_section_card, {
                          title: "代理域名后缀 (DOMAIN-SUFFIX)",
                          placeholder: "输入域名如 google.com，支持多行/批量粘贴",
                          items: config.proxyDomains,
                          "rule-type": "domain",
                          "badge-color": "bg-rose-500/10 text-rose-300 border-rose-500/20 hover:border-rose-500/40",
                          onChange: markDirty
                        }, null, 8 /* PROPS */, ["items", "onChange"])
                      ], 512 /* NEED_PATCH */), [
                        [_vShow, proxyTab === 'domain']
                      ]),
                      _createCommentVNode(" 代理关键词 "),
                      _withDirectives(_createElementVNode("div", null, [
                        _createVNode(_component_rule_section_card, {
                          title: "代理关键词 (DOMAIN-KEYWORD)",
                          placeholder: "输入关键词如 speedtest / openai / walkai",
                          items: config.proxyKeywords,
                          "rule-type": "keyword",
                          "badge-color": "bg-pink-500/10 text-pink-300 border-pink-500/20",
                          onChange: markDirty
                        }, null, 8 /* PROPS */, ["items", "onChange"])
                      ], 512 /* NEED_PATCH */), [
                        [_vShow, proxyTab === 'keyword']
                      ]),
                      _createCommentVNode(" 代理 IP "),
                      _withDirectives(_createElementVNode("div", null, [
                        _createVNode(_component_rule_section_card, {
                          title: "代理 IP 段 (IP-CIDR)",
                          placeholder: "输入 IP 如 152.53.83.157/32",
                          items: config.proxyIps,
                          "rule-type": "ip",
                          "badge-color": "bg-amber-500/10 text-amber-300 border-amber-500/20",
                          onChange: markDirty
                        }, null, 8 /* PROPS */, ["items", "onChange"])
                      ], 512 /* NEED_PATCH */), [
                        [_vShow, proxyTab === 'ip']
                      ]),
                      _createCommentVNode(" 代理进程 "),
                      _withDirectives(_createElementVNode("div", null, [
                        _createVNode(_component_rule_section_card, {
                          title: "代理程序进程名 (PROCESS-NAME - 强制代理应用)",
                          placeholder: "输入进程名如 Antigravity / Kiro.exe，支持多行批量粘贴",
                          items: config.proxyProcesses,
                          "rule-type": "process",
                          "badge-color": "bg-purple-500/10 text-purple-300 border-purple-500/20",
                          onChange: markDirty
                        }, null, 8 /* PROPS */, ["items", "onChange"])
                      ], 512 /* NEED_PATCH */), [
                        [_vShow, proxyTab === 'process']
                      ])
                    ]),
                    _createCommentVNode(" 强制直连 (Force Direct) "),
                    _createElementVNode("div", _hoisted_429, [
                      _createElementVNode("div", _hoisted_430, [
                        _cache[180] || (_cache[180] = _createElementVNode("div", { class: "flex items-center gap-2" }, [
                          _createElementVNode("span", { class: "w-2.5 h-2.5 rounded-full bg-emerald-500 animate-pulse" }),
                          _createElementVNode("h2", { class: "text-base font-bold text-white" }, "强制走直连 (Force Direct)")
                        ], -1 /* CACHED */)),
                        _createElementVNode("span", _hoisted_431, " 共 " + _toDisplayString((config.directDomains || []).length + (config.directKeywords || []).length + (config.directIps || []).length + (config.directProcesses || []).length) + " 条 ", 1 /* TEXT */)
                      ]),
                      _createCommentVNode(" 直连规则分类切换 Tab 胶囊 "),
                      _createElementVNode("div", _hoisted_432, [
                        _createElementVNode("button", {
                          onClick: $event => (directTab = 'domain'),
                          class: _normalizeClass([directTab === 'domain' ? 'bg-emerald-500 text-slate-950 font-bold shadow-sm' : 'text-slate-400 hover:text-white', "py-1.5 rounded-lg transition-all text-center flex items-center justify-center gap-1 cursor-pointer"])
                        }, [
                          _cache[181] || (_cache[181] = _createElementVNode("span", null, "🌐 域名", -1 /* CACHED */)),
                          _createElementVNode("span", _hoisted_434, "(" + _toDisplayString((config.directDomains || []).length) + ")", 1 /* TEXT */)
                        ], 10 /* CLASS, PROPS */, _hoisted_433),
                        _createElementVNode("button", {
                          onClick: $event => (directTab = 'keyword'),
                          class: _normalizeClass([directTab === 'keyword' ? 'bg-emerald-500 text-slate-950 font-bold shadow-sm' : 'text-slate-400 hover:text-white', "py-1.5 rounded-lg transition-all text-center flex items-center justify-center gap-1 cursor-pointer"])
                        }, [
                          _cache[182] || (_cache[182] = _createElementVNode("span", null, "🔍 关键词", -1 /* CACHED */)),
                          _createElementVNode("span", _hoisted_436, "(" + _toDisplayString((config.directKeywords || []).length) + ")", 1 /* TEXT */)
                        ], 10 /* CLASS, PROPS */, _hoisted_435),
                        _createElementVNode("button", {
                          onClick: $event => (directTab = 'ip'),
                          class: _normalizeClass([directTab === 'ip' ? 'bg-emerald-500 text-slate-950 font-bold shadow-sm' : 'text-slate-400 hover:text-white', "py-1.5 rounded-lg transition-all text-center flex items-center justify-center gap-1 cursor-pointer"])
                        }, [
                          _cache[183] || (_cache[183] = _createElementVNode("span", null, "🔢 IP段", -1 /* CACHED */)),
                          _createElementVNode("span", _hoisted_438, "(" + _toDisplayString((config.directIps || []).length) + ")", 1 /* TEXT */)
                        ], 10 /* CLASS, PROPS */, _hoisted_437),
                        _createElementVNode("button", {
                          onClick: $event => (directTab = 'process'),
                          class: _normalizeClass([directTab === 'process' ? 'bg-emerald-500 text-slate-950 font-bold shadow-sm' : 'text-slate-400 hover:text-white', "py-1.5 rounded-lg transition-all text-center flex items-center justify-center gap-1 cursor-pointer"])
                        }, [
                          _cache[184] || (_cache[184] = _createElementVNode("span", null, "💻 进程名", -1 /* CACHED */)),
                          _createElementVNode("span", _hoisted_440, "(" + _toDisplayString((config.directProcesses || []).length) + ")", 1 /* TEXT */)
                        ], 10 /* CLASS, PROPS */, _hoisted_439)
                      ]),
                      _createCommentVNode(" 直连域名 "),
                      _withDirectives(_createElementVNode("div", null, [
                        _createVNode(_component_rule_section_card, {
                          title: "直连域名后缀 (DOMAIN-SUFFIX)",
                          placeholder: "输入域名如 mi.com / gitee.com，支持多行粘贴",
                          items: config.directDomains,
                          "rule-type": "domain",
                          "badge-color": "bg-emerald-500/10 text-emerald-300 border-emerald-500/20",
                          onChange: markDirty
                        }, null, 8 /* PROPS */, ["items", "onChange"])
                      ], 512 /* NEED_PATCH */), [
                        [_vShow, directTab === 'domain']
                      ]),
                      _createCommentVNode(" 直连关键词 "),
                      _withDirectives(_createElementVNode("div", null, [
                        _createVNode(_component_rule_section_card, {
                          title: "直连关键词 (DOMAIN-KEYWORD)",
                          placeholder: "输入关键词如 bilivideo / 123pan / wps",
                          items: config.directKeywords,
                          "rule-type": "keyword",
                          "badge-color": "bg-teal-500/10 text-teal-300 border-teal-500/20",
                          onChange: markDirty
                        }, null, 8 /* PROPS */, ["items", "onChange"])
                      ], 512 /* NEED_PATCH */), [
                        [_vShow, directTab === 'keyword']
                      ]),
                      _createCommentVNode(" 直连 IP "),
                      _withDirectives(_createElementVNode("div", null, [
                        _createVNode(_component_rule_section_card, {
                          title: "直连 IP 段 (IP-CIDR)",
                          placeholder: "输入直连 IP 如 156.238.228.226/32",
                          items: config.directIps,
                          "rule-type": "ip",
                          "badge-color": "bg-blue-500/10 text-blue-300 border-blue-500/20",
                          onChange: markDirty
                        }, null, 8 /* PROPS */, ["items", "onChange"])
                      ], 512 /* NEED_PATCH */), [
                        [_vShow, directTab === 'ip']
                      ]),
                      _createCommentVNode(" 直连进程 "),
                      _withDirectives(_createElementVNode("div", null, [
                        _createVNode(_component_rule_section_card, {
                          title: "直连程序进程名 (PROCESS-NAME - 强制直连应用)",
                          placeholder: "输入进程名如 WeChat / QQ / wpsoffice，支持多行批量粘贴",
                          items: config.directProcesses,
                          "rule-type": "process",
                          "badge-color": "bg-cyan-500/10 text-cyan-300 border-cyan-500/20",
                          onChange: markDirty
                        }, null, 8 /* PROPS */, ["items", "onChange"])
                      ], 512 /* NEED_PATCH */), [
                        [_vShow, directTab === 'process']
                      ])
                    ])
                  ]),
                  _createCommentVNode(" Fake-IP 过滤名单 "),
                  _createElementVNode("div", _hoisted_441, [
                    _createElementVNode("div", _hoisted_442, [
                      _cache[185] || (_cache[185] = _createElementVNode("div", null, [
                        _createElementVNode("h3", { class: "text-sm font-bold text-white" }, "Fake-IP 排除名单 (本地直连解析真实 IP 防风控)"),
                        _createElementVNode("p", { class: "text-xs text-slate-400 mt-0.5" }, "这些域名跳过 Fake-IP 模式，防止阿里/极验/微信/网易等登录风控校验报错")
                      ], -1 /* CACHED */)),
                      _createElementVNode("span", _hoisted_443, _toDisplayString((config.fakeIpFilter || []).length) + " 条 ", 1 /* TEXT */)
                    ]),
                    _createVNode(_component_rule_section_card, {
                      title: "",
                      placeholder: "输入如 +.mi.com / +.bilibili.com，支持多行粘贴",
                      items: config.fakeIpFilter,
                      "rule-type": "general",
                      "badge-color": "bg-slate-800 text-slate-200 border-slate-700",
                      onChange: markDirty
                    }, null, 8 /* PROPS */, ["items", "onChange"])
                  ])
                ], 512 /* NEED_PATCH */), [
                  [_vShow, activeTab === 'gui']
                ]),
                _createCommentVNode(" ========================================== "),
                _createCommentVNode(" Tab 2: 纯 JS 代码编辑器 "),
                _createCommentVNode(" ========================================== "),
                _withDirectives(_createElementVNode("div", _hoisted_444, [
                  _createElementVNode("div", _hoisted_445, [
                    _createElementVNode("div", null, [
                      _cache[186] || (_cache[186] = _createElementVNode("div", { class: "text-sm font-semibold text-white flex items-center gap-2" }, [
                        _createElementVNode("span", null, "运行模式切换"),
                        _createElementVNode("span", { class: "text-xs font-normal text-slate-400" }, "(自由选择编译机制)")
                      ], -1 /* CACHED */)),
                      _createElementVNode("p", _hoisted_446, _toDisplayString(config.mode === 'gui' ? '当前为【GUI 模板自动编译模式】，编辑器只读呈现编译后 JS' : '当前为【全自由纯 JS 模式】，系统将直接分发你在下方编写的代码'), 1 /* TEXT */)
                    ]),
                    _createElementVNode("div", _hoisted_447, [
                      _createElementVNode("button", {
                        onClick: $event => (switchMode('gui')),
                        class: _normalizeClass([config.mode === 'gui' ? 'bg-cyan-500 text-slate-950 font-bold' : 'text-slate-400 hover:text-white', "px-3.5 py-1.5 rounded-lg text-xs transition-all cursor-pointer"])
                      }, " GUI 模板编译 ", 10 /* CLASS, PROPS */, _hoisted_448),
                      _createElementVNode("button", {
                        onClick: $event => (switchMode('custom')),
                        class: _normalizeClass([config.mode === 'custom' ? 'bg-cyan-500 text-slate-950 font-bold' : 'text-slate-400 hover:text-white', "px-3.5 py-1.5 rounded-lg text-xs transition-all cursor-pointer"])
                      }, " 自由纯 JS 脚本 ", 10 /* CLASS, PROPS */, _hoisted_449)
                    ])
                  ]),
                  _createElementVNode("div", _hoisted_450, [
                    _createElementVNode("div", _hoisted_451, [
                      _cache[191] || (_cache[191] = _createElementVNode("span", { class: "text-xs text-slate-400 font-mono" }, "main(config, profileName) 代码预览与编辑", -1 /* CACHED */)),
                      _createElementVNode("div", _hoisted_452, [
                        (storageMode === 'cloud' && !currentUser.isGuest)
                          ? (_openBlock(), _createElementBlock("button", {
                              key: 0,
                              onClick: copyRulesJsUrl,
                              class: "text-xs text-purple-300 hover:text-white bg-purple-500/10 hover:bg-purple-500/20 border border-purple-500/30 flex items-center gap-1.5 px-3 py-1.5 rounded-lg transition-all font-semibold cursor-pointer",
                              title: "复制直接可供客户端引入的 JS 规则脚本 URL 链接"
                            }, [...(_cache[187] || (_cache[187] = [
                              _createElementVNode("svg", {
                                class: "w-3.5 h-3.5",
                                fill: "none",
                                stroke: "currentColor",
                                viewBox: "0 0 24 24"
                              }, [
                                _createElementVNode("path", {
                                  "stroke-linecap": "round",
                                  "stroke-linejoin": "round",
                                  "stroke-width": "2",
                                  d: "M13.828 10.172a4 4 0 00-5.656 0l-4 4a4 4 0 105.656 5.656l1.102-1.101m-.758-4.899a4 4 0 005.656 0l4-4a4 4 0 00-5.656-5.656l-1.1 1.1"
                                })
                              ], -1 /* CACHED */),
                              _createElementVNode("span", null, "⚡ 复制 JS 脚本直链", -1 /* CACHED */)
                            ]))], 8 /* PROPS */, _hoisted_453))
                          : (_openBlock(), _createElementBlock("button", {
                              key: 1,
                              onClick: $event => (downloadLocalCompiled('js')),
                              class: "text-xs text-purple-300 hover:text-white bg-purple-500/10 hover:bg-purple-500/20 border border-purple-500/30 flex items-center gap-1.5 px-3 py-1.5 rounded-lg transition-all font-semibold cursor-pointer",
                              title: "下载当前本地 JS 覆写脚本文件"
                            }, [...(_cache[188] || (_cache[188] = [
                              _createElementVNode("svg", {
                                class: "w-3.5 h-3.5",
                                fill: "none",
                                stroke: "currentColor",
                                viewBox: "0 0 24 24"
                              }, [
                                _createElementVNode("path", {
                                  "stroke-linecap": "round",
                                  "stroke-linejoin": "round",
                                  "stroke-width": "2",
                                  d: "M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4"
                                })
                              ], -1 /* CACHED */),
                              _createElementVNode("span", null, "📥 下载 JS 脚本文件", -1 /* CACHED */)
                            ]))], 8 /* PROPS */, _hoisted_454)),
                        _createElementVNode("button", {
                          onClick: parseCurrentEditorToGui,
                          class: "text-xs text-cyan-400 hover:text-cyan-300 bg-cyan-500/10 hover:bg-cyan-500/20 border border-cyan-500/30 flex items-center gap-1.5 px-3 py-1.5 rounded-lg transition-all font-semibold cursor-pointer",
                          title: "将当前编辑器里的 JS 脚本逆向解析并映射到 GUI 可视化模式"
                        }, [...(_cache[189] || (_cache[189] = [
                          _createElementVNode("svg", {
                            class: "w-3.5 h-3.5",
                            fill: "none",
                            stroke: "currentColor",
                            viewBox: "0 0 24 24"
                          }, [
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M19 14l-7 7m0 0l-7-7m7 7V3"
                            })
                          ], -1 /* CACHED */),
                          _createElementVNode("span", null, "📥 智能解析当前代码到 GUI", -1 /* CACHED */)
                        ]))], 8 /* PROPS */, _hoisted_455),
                        _createElementVNode("button", {
                          onClick: copyCode,
                          class: "text-xs text-slate-300 hover:text-white flex items-center gap-1 bg-slate-950 px-3 py-1.5 rounded-lg border border-slate-800 transition-colors cursor-pointer"
                        }, [...(_cache[190] || (_cache[190] = [
                          _createElementVNode("svg", {
                            class: "w-3.5 h-3.5",
                            fill: "none",
                            stroke: "currentColor",
                            viewBox: "0 0 24 24"
                          }, [
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M8 5H6a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2v-1M8 5a2 2 0 002 2h2a2 2 0 002-2M8 5a2 2 0 002-2h2a2 2 0 002-2m0 0h2a2 2 0 012-2h2a2 2 0 012 2m0 0h2a2 2 0 012 2v3m2 4H10m0 0l3-3m-3 3l3 3"
                            })
                          ], -1 /* CACHED */),
                          _createElementVNode("span", null, "复制代码", -1 /* CACHED */)
                        ]))], 8 /* PROPS */, _hoisted_456)
                      ])
                    ]),
                    _cache[192] || (_cache[192] = _createElementVNode("div", {
                      id: "code-editor-container",
                      class: "rounded-xl overflow-hidden border border-slate-800"
                    }, null, -1 /* CACHED */))
                  ])
                ], 512 /* NEED_PATCH */), [
                  [_vShow, activeTab === 'editor']
                ]),
                _createCommentVNode(" ========================================== "),
                _createCommentVNode(" Tab 3: 多端客户端接入配置 & 安全设置 "),
                _createCommentVNode(" ========================================== "),
                _withDirectives(_createElementVNode("div", _hoisted_457, [
                  _createCommentVNode(" 顶部：全局订阅 Token (云端模式) 或 离线模式提示 (本地模式) "),
                  (storageMode === 'cloud' && !currentUser.isGuest)
                    ? (_openBlock(), _createElementBlock("div", _hoisted_458, [
                        _createElementVNode("div", _hoisted_459, [
                          _createElementVNode("div", _hoisted_460, [
                            _createElementVNode("div", _hoisted_461, [
                              _cache[193] || (_cache[193] = _createElementVNode("span", { class: "text-sm font-bold text-white" }, "🔑 我的专属安全访问密钥 (Subscription & Rules Token)", -1 /* CACHED */)),
                              _cache[194] || (_cache[194] = _createElementVNode("span", { class: "text-[10px] bg-cyan-500/10 text-cyan-300 px-2 py-0.5 rounded-full border border-cyan-500/20 font-mono" }, "通用鉴权", -1 /* CACHED */)),
                              isTokenExpired
                                ? (_openBlock(), _createElementBlock("span", _hoisted_462, "⚠️ 密钥已过期"))
                                : (config.tokenExpiresAt)
                                  ? (_openBlock(), _createElementBlock("span", _hoisted_463, "到期: " + _toDisplayString(formatDate(config.tokenExpiresAt)), 1 /* TEXT */))
                                  : (_openBlock(), _createElementBlock("span", _hoisted_464, "✨ 永久有效"))
                            ]),
                            _createElementVNode("div", _hoisted_465, [
                              _cache[195] || (_cache[195] = _createElementVNode("span", null, "密钥 Token:", -1 /* CACHED */)),
                              _createElementVNode("span", _hoisted_466, _toDisplayString(config.subscriptionToken), 1 /* TEXT */),
                              _cache[196] || (_cache[196] = _createElementVNode("span", { class: "text-[11px] text-slate-500 font-sans hidden sm:inline" }, "（统一鉴权聚合订阅与纯规则分流脚本）", -1 /* CACHED */))
                            ])
                          ]),
                          _createCommentVNode(" 操作按钮与到期设定 "),
                          _createElementVNode("div", _hoisted_467, [
                            _createElementVNode("div", _hoisted_468, [
                              _cache[197] || (_cache[197] = _createElementVNode("span", { class: "absolute left-2.5 flex items-center pointer-events-none text-cyan-400 z-10" }, [
                                _createElementVNode("svg", {
                                  class: "w-3.5 h-3.5",
                                  fill: "none",
                                  stroke: "currentColor",
                                  viewBox: "0 0 24 24"
                                }, [
                                  _createElementVNode("path", {
                                    "stroke-linecap": "round",
                                    "stroke-linejoin": "round",
                                    "stroke-width": "2",
                                    d: "M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z"
                                  })
                                ])
                              ], -1 /* CACHED */)),
                              _withDirectives(_createElementVNode("input", {
                                type: "date",
                                style: {"color-scheme":"dark"},
                                "onUpdate:modelValue": $event => ((tokenExpiryInput) = $event),
                                class: "left-calendar-input bg-slate-950 text-xs text-cyan-300 border border-slate-800 rounded-xl pl-8 pr-2.5 py-1.5 focus:outline-none focus:border-cyan-500 font-mono cursor-pointer relative z-0"
                              }, null, 8 /* PROPS */, _hoisted_469), [
                                [_vModelText, tokenExpiryInput]
                              ])
                            ]),
                            _createElementVNode("button", {
                              onClick: saveTokenExpiry,
                              class: "bg-cyan-500 hover:bg-cyan-400 text-slate-950 font-semibold text-xs px-3 py-1.5 rounded-xl transition-all cursor-pointer"
                            }, " 保存有效期 ", 8 /* PROPS */, _hoisted_470),
                            _createElementVNode("button", {
                              onClick: clearTokenExpiry,
                              class: "bg-slate-800 hover:bg-slate-700 text-slate-300 text-xs px-3 py-1.5 rounded-xl transition-all border border-slate-700 cursor-pointer"
                            }, " 设为永久 ", 8 /* PROPS */, _hoisted_471),
                            _createElementVNode("button", {
                              onClick: regenerateToken,
                              class: "bg-rose-500/10 hover:bg-rose-500/20 text-rose-400 border border-rose-500/30 text-xs px-3 py-1.5 rounded-xl transition-all cursor-pointer"
                            }, " 重置 Token ", 8 /* PROPS */, _hoisted_472)
                          ])
                        ])
                      ]))
                    : (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
                        _createCommentVNode(" 本地离线模式顶部横幅 (替代 Token 卡片) "),
                        _createElementVNode("div", _hoisted_473, [
                          _createElementVNode("div", _hoisted_474, [
                            _cache[199] || (_cache[199] = _createStaticVNode("<div class=\"space-y-1\"><div class=\"flex items-center gap-2 flex-wrap\"><span class=\"text-sm font-bold text-white flex items-center gap-1.5\"><span>🛡️ 浏览器本地模式</span></span><span class=\"text-[10px] bg-emerald-500/10 text-emerald-300 px-2 py-0.5 rounded-full border border-emerald-500/20 font-mono\">本地持久化 · 服务端不落盘</span></div><p class=\"text-xs text-slate-400 leading-relaxed\"> 所有订阅与分流规则仅持久化在当前浏览器 LocalStorage 中。生成文件时服务端会临时处理配置但不落盘；本地模式不提供自动更新直链。 </p></div>", 1)),
                            _createElementVNode("div", _hoisted_475, [
                              (currentUser.isGuest && systemSettings.allowRegistration)
                                ? (_openBlock(), _createElementBlock("button", {
                                    key: 0,
                                    onClick: $event => (showPromoteModal = true),
                                    class: "px-4 py-2 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white font-semibold text-xs rounded-xl shadow-lg shadow-cyan-500/20 transition-all cursor-pointer whitespace-nowrap flex items-center gap-1.5"
                                  }, [...(_cache[198] || (_cache[198] = [
                                    _createElementVNode("span", null, "☁️ 注册并升级云端 (开启 24h 自动拉取)", -1 /* CACHED */)
                                  ]))], 8 /* PROPS */, _hoisted_476))
                                : _createCommentVNode("v-if", true)
                            ])
                          ])
                        ])
                      ], 2112 /* STABLE_FRAGMENT, DEV_ROOT_FRAGMENT */)),
                  _createCommentVNode(" 主体：客户端接入中心 "),
                  _createElementVNode("div", _hoisted_477, [
                    _createCommentVNode(" 顶部：大类模式选择栏 (云端模式显示 规则 vs 聚合订阅; 本地模式显示 导出配置 vs 导入指引) "),
                    _createCommentVNode(" 云端模式标签 "),
                    (storageMode === 'cloud' && !currentUser.isGuest)
                      ? (_openBlock(), _createElementBlock("div", _hoisted_478, [
                          _createCommentVNode(" 类别 1: 纯规则分流 "),
                          _createElementVNode("button", {
                            onClick: $event => (clientCategory = 'rules'),
                            class: _normalizeClass([clientCategory === 'rules' ? 'bg-purple-950/40 border-purple-500 shadow-lg shadow-purple-950/50' : 'bg-slate-950/60 border-slate-800 hover:border-slate-700 opacity-70 hover:opacity-100', "text-left p-4 rounded-2xl border transition-all cursor-pointer flex items-start gap-3.5"])
                          }, [
                            _cache[202] || (_cache[202] = _createElementVNode("div", { class: "w-10 h-10 rounded-xl bg-purple-500/20 text-purple-300 border border-purple-500/30 flex items-center justify-center text-lg shrink-0" }, " ⚡ ", -1 /* CACHED */)),
                            _createElementVNode("div", _hoisted_480, [
                              _createElementVNode("div", _hoisted_481, [
                                _cache[200] || (_cache[200] = _createElementVNode("span", { class: "text-sm font-bold text-white" }, "纯规则分流接入", -1 /* CACHED */)),
                                (clientCategory === 'rules')
                                  ? (_openBlock(), _createElementBlock("span", _hoisted_482, "当前"))
                                  : _createCommentVNode("v-if", true)
                              ]),
                              _cache[201] || (_cache[201] = _createElementVNode("p", { class: "text-[11px] text-slate-400 leading-relaxed" }, "无需更换机场订阅，保持原节点，无侵入式注入策略组分流与防污染 DNS", -1 /* CACHED */))
                            ])
                          ], 10 /* CLASS, PROPS */, _hoisted_479),
                          _createCommentVNode(" 类别 2: 全托管聚合订阅 "),
                          _createElementVNode("button", {
                            onClick: $event => (clientCategory = 'subs'),
                            class: _normalizeClass([clientCategory === 'subs' ? 'bg-cyan-950/40 border-cyan-500 shadow-lg shadow-cyan-950/50' : 'bg-slate-950/60 border-slate-800 hover:border-slate-700 opacity-70 hover:opacity-100', "text-left p-4 rounded-2xl border transition-all cursor-pointer flex items-start gap-3.5"])
                          }, [
                            _cache[205] || (_cache[205] = _createElementVNode("div", { class: "w-10 h-10 rounded-xl bg-cyan-500/20 text-cyan-300 border border-cyan-500/30 flex items-center justify-center text-lg shrink-0" }, " 🛰️ ", -1 /* CACHED */)),
                            _createElementVNode("div", _hoisted_484, [
                              _createElementVNode("div", _hoisted_485, [
                                _cache[203] || (_cache[203] = _createElementVNode("span", { class: "text-sm font-bold text-white" }, "全托管聚合订阅", -1 /* CACHED */)),
                                (clientCategory === 'subs')
                                  ? (_openBlock(), _createElementBlock("span", _hoisted_486, "当前"))
                                  : _createCommentVNode("v-if", true)
                              ]),
                              _cache[204] || (_cache[204] = _createElementVNode("p", { class: "text-[11px] text-slate-400 leading-relaxed" }, "SubHub 统一托管多机场，自动清洗节点名称与国旗，统一下发多客户端配置", -1 /* CACHED */))
                            ])
                          ], 10 /* CLASS, PROPS */, _hoisted_483),
                          _createCommentVNode(" 类别 3: FAQ 常见疑问 "),
                          _createElementVNode("button", {
                            onClick: $event => (clientCategory = 'faq'),
                            class: _normalizeClass([clientCategory === 'faq' ? 'bg-slate-800/80 border-slate-600 shadow-lg' : 'bg-slate-950/60 border-slate-800 hover:border-slate-700 opacity-70 hover:opacity-100', "text-left p-4 rounded-2xl border transition-all cursor-pointer flex items-start gap-3.5"])
                          }, [
                            _cache[208] || (_cache[208] = _createElementVNode("div", { class: "w-10 h-10 rounded-xl bg-slate-800 text-slate-300 border border-slate-700 flex items-center justify-center text-lg shrink-0" }, " ❓ ", -1 /* CACHED */)),
                            _createElementVNode("div", _hoisted_488, [
                              _createElementVNode("div", _hoisted_489, [
                                _cache[206] || (_cache[206] = _createElementVNode("span", { class: "text-sm font-bold text-white" }, "常见问题 FAQ", -1 /* CACHED */)),
                                (clientCategory === 'faq')
                                  ? (_openBlock(), _createElementBlock("span", _hoisted_490, "当前"))
                                  : _createCommentVNode("v-if", true)
                              ]),
                              _cache[207] || (_cache[207] = _createElementVNode("p", { class: "text-[11px] text-slate-400 leading-relaxed" }, "403 权限排查、移动端应用进程规则限制、国内域名加速与多端同步机制", -1 /* CACHED */))
                            ])
                          ], 10 /* CLASS, PROPS */, _hoisted_487)
                        ]))
                      : (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
                          _createCommentVNode(" 本地离线模式专属标签 "),
                          _createElementVNode("div", _hoisted_491, [
                            _createCommentVNode(" 本地类别 1: 一键生成并下载文件 "),
                            _createElementVNode("button", {
                              onClick: $event => (clientCategory = 'subs'),
                              class: _normalizeClass([clientCategory === 'subs' || clientCategory === 'rules' ? 'bg-emerald-950/40 border-emerald-500 shadow-lg shadow-emerald-950/50' : 'bg-slate-950/60 border-slate-800 hover:border-slate-700 opacity-70 hover:opacity-100', "text-left p-4 rounded-2xl border transition-all cursor-pointer flex items-start gap-3.5"])
                            }, [
                              _cache[211] || (_cache[211] = _createElementVNode("div", { class: "w-10 h-10 rounded-xl bg-emerald-500/20 text-emerald-300 border border-emerald-500/30 flex items-center justify-center text-lg shrink-0" }, " 📥 ", -1 /* CACHED */)),
                              _createElementVNode("div", _hoisted_493, [
                                _createElementVNode("div", _hoisted_494, [
                                  _cache[209] || (_cache[209] = _createElementVNode("span", { class: "text-sm font-bold text-white" }, "一键导出客户端配置", -1 /* CACHED */)),
                                  (clientCategory === 'subs' || clientCategory === 'rules')
                                    ? (_openBlock(), _createElementBlock("span", _hoisted_495, "当前"))
                                    : _createCommentVNode("v-if", true)
                                ]),
                                _cache[210] || (_cache[210] = _createElementVNode("p", { class: "text-[11px] text-slate-400 leading-relaxed" }, "由当前 SubHub 服务即时清洗编译 Clash YAML、Sing-box JSON、Surge、Base64 与 JS 脚本", -1 /* CACHED */))
                              ])
                            ], 10 /* CLASS, PROPS */, _hoisted_492),
                            _createCommentVNode(" 本地类别 2: 客户端离线手动导入步骤 "),
                            _createElementVNode("button", {
                              onClick: $event => (clientCategory = 'guide'),
                              class: _normalizeClass([clientCategory === 'guide' ? 'bg-cyan-950/40 border-cyan-500 shadow-lg shadow-cyan-950/50' : 'bg-slate-950/60 border-slate-800 hover:border-slate-700 opacity-70 hover:opacity-100', "text-left p-4 rounded-2xl border transition-all cursor-pointer flex items-start gap-3.5"])
                            }, [
                              _cache[214] || (_cache[214] = _createElementVNode("div", { class: "w-10 h-10 rounded-xl bg-cyan-500/20 text-cyan-300 border border-cyan-500/30 flex items-center justify-center text-lg shrink-0" }, " 📖 ", -1 /* CACHED */)),
                              _createElementVNode("div", _hoisted_497, [
                                _createElementVNode("div", _hoisted_498, [
                                  _cache[212] || (_cache[212] = _createElementVNode("span", { class: "text-sm font-bold text-white" }, "离线导入客户端指南", -1 /* CACHED */)),
                                  (clientCategory === 'guide')
                                    ? (_openBlock(), _createElementBlock("span", _hoisted_499, "当前"))
                                    : _createCommentVNode("v-if", true)
                                ]),
                                _cache[213] || (_cache[213] = _createElementVNode("p", { class: "text-[11px] text-slate-400 leading-relaxed" }, "提供 Clash Verge Rev、Mihomo Party、Sing-box、Surge、Shadowrocket 本地导入图文指南", -1 /* CACHED */))
                              ])
                            ], 10 /* CLASS, PROPS */, _hoisted_496),
                            _createCommentVNode(" 本地类别 3: FAQ 常见疑问 "),
                            _createElementVNode("button", {
                              onClick: $event => (clientCategory = 'faq'),
                              class: _normalizeClass([clientCategory === 'faq' ? 'bg-slate-800/80 border-slate-600 shadow-lg' : 'bg-slate-950/60 border-slate-800 hover:border-slate-700 opacity-70 hover:opacity-100', "text-left p-4 rounded-2xl border transition-all cursor-pointer flex items-start gap-3.5"])
                            }, [
                              _cache[217] || (_cache[217] = _createElementVNode("div", { class: "w-10 h-10 rounded-xl bg-slate-800 text-slate-300 border border-slate-700 flex items-center justify-center text-lg shrink-0" }, " ❓ ", -1 /* CACHED */)),
                              _createElementVNode("div", _hoisted_501, [
                                _createElementVNode("div", _hoisted_502, [
                                  _cache[215] || (_cache[215] = _createElementVNode("span", { class: "text-sm font-bold text-white" }, "常见问题 FAQ", -1 /* CACHED */)),
                                  (clientCategory === 'faq')
                                    ? (_openBlock(), _createElementBlock("span", _hoisted_503, "当前"))
                                    : _createCommentVNode("v-if", true)
                                ]),
                                _cache[216] || (_cache[216] = _createElementVNode("p", { class: "text-[11px] text-slate-400 leading-relaxed" }, "浏览器本地模式与云端直链差异、单机数据备份导入导出与跨机同步说明", -1 /* CACHED */))
                              ])
                            ], 10 /* CLASS, PROPS */, _hoisted_500)
                          ])
                        ], 2112 /* STABLE_FRAGMENT, DEV_ROOT_FRAGMENT */)),
                    _createCommentVNode(" ============================================================== "),
                    _createCommentVNode(" 专区 1 (云端模式): ⚡ 纯规则分流模式 (JS Script Override) "),
                    _createCommentVNode(" ============================================================== "),
                    (storageMode === 'cloud' && !currentUser.isGuest && clientCategory === 'rules')
                      ? (_openBlock(), _createElementBlock("div", _hoisted_504, [
                          _createCommentVNode(" 纯规则脚本直链横幅 "),
                          _createElementVNode("div", _hoisted_505, [
                            _createElementVNode("div", _hoisted_506, [
                              _cache[219] || (_cache[219] = _createElementVNode("div", null, [
                                _createElementVNode("h3", { class: "text-sm font-bold text-purple-300 flex items-center gap-1.5" }, [
                                  _createElementVNode("span", null, "⚡ 纯规则分流动态预处理脚本 (JS Override Script)")
                                ]),
                                _createElementVNode("p", { class: "text-xs text-slate-400 mt-0.5" }, [
                                  _createTextVNode(" 此脚本仅包含你配置的策略组逻辑、分流规则集与 DNS 防污染参数，"),
                                  _createElementVNode("strong", null, "不会修改你在客户端已导入的机场节点"),
                                  _createTextVNode("。 ")
                                ])
                              ], -1 /* CACHED */)),
                              _createElementVNode("button", {
                                onClick: copyRulesJsUrl,
                                class: "bg-purple-600 hover:bg-purple-500 text-white font-semibold text-xs px-4 py-2 rounded-xl shadow-lg shadow-purple-600/25 transition-all flex items-center justify-center gap-1.5 cursor-pointer shrink-0"
                              }, [...(_cache[218] || (_cache[218] = [
                                _createElementVNode("span", null, "📋 复制纯规则 JS 脚本直链", -1 /* CACHED */)
                              ]))], 8 /* PROPS */, _hoisted_507)
                            ]),
                            _createElementVNode("div", _hoisted_508, [
                              _createElementVNode("span", _hoisted_509, _toDisplayString(rulesJsUrl), 1 /* TEXT */),
                              _cache[220] || (_cache[220] = _createElementVNode("span", { class: "text-[10px] text-slate-500 shrink-0" }, "适用于 Clash Verge / Mihomo", -1 /* CACHED */))
                            ])
                          ]),
                          _createCommentVNode(" 客户端子标签切换 "),
                          _createElementVNode("div", _hoisted_510, [
                            _createElementVNode("button", {
                              onClick: $event => (clientRulesSubTab = 'verge'),
                              class: _normalizeClass([clientRulesSubTab === 'verge' ? 'bg-purple-500/20 text-purple-300 font-bold border-purple-500/40' : 'text-slate-400 hover:text-white border-transparent', "px-3.5 py-1.5 rounded-xl border transition-all cursor-pointer"])
                            }, " 🖥️ Clash Verge Rev (扩展脚本 Script) ", 10 /* CLASS, PROPS */, _hoisted_511),
                            _createElementVNode("button", {
                              onClick: $event => (clientRulesSubTab = 'mihomo_party'),
                              class: _normalizeClass([clientRulesSubTab === 'mihomo_party' ? 'bg-purple-500/20 text-purple-300 font-bold border-purple-500/40' : 'text-slate-400 hover:text-white border-transparent', "px-3.5 py-1.5 rounded-xl border transition-all cursor-pointer"])
                            }, " ⚡ Mihomo Party / 预处理覆写 ", 10 /* CLASS, PROPS */, _hoisted_512)
                          ]),
                          _createCommentVNode(" Clash Verge Rev 步骤 "),
                          _withDirectives(_createElementVNode("div", _hoisted_513, [
                            _createElementVNode("div", _hoisted_514, [
                              _cache[221] || (_cache[221] = _createElementVNode("div", { class: "flex items-center gap-2" }, [
                                _createElementVNode("span", { class: "w-6 h-6 rounded-full bg-purple-500/20 text-purple-300 border border-purple-500/30 text-xs font-bold flex items-center justify-center" }, "1"),
                                _createElementVNode("span", { class: "text-xs font-bold text-white" }, "获取规则脚本直链")
                              ], -1 /* CACHED */)),
                              _cache[222] || (_cache[222] = _createElementVNode("p", { class: "text-[11px] text-slate-400" }, "点击上方或下方按钮复制 SubHub 的 JS 脚本直链：", -1 /* CACHED */)),
                              _createElementVNode("button", {
                                onClick: copyRulesJsUrl,
                                class: "w-full py-2 bg-purple-600 hover:bg-purple-500 text-white rounded-xl text-xs font-semibold shadow-md shadow-purple-600/20 transition-all cursor-pointer"
                              }, " 复制 JS 规则链接 ", 8 /* PROPS */, _hoisted_515)
                            ]),
                            _cache[223] || (_cache[223] = _createStaticVNode("<div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-purple-500/20 text-purple-300 border border-purple-500/30 text-xs font-bold flex items-center justify-center\">2</span><span class=\"text-xs font-bold text-white\">在客户端新建 Script</span></div><p class=\"text-[11px] text-slate-400\"> 打开 <strong>Clash Verge Rev</strong> -&gt; 进入 <strong>「订阅」</strong> -&gt; 点击 <strong>「新建」</strong> -&gt; 类型选择 <strong>「Script」</strong>，输入名称 <code class=\"text-purple-300 font-mono\">SubHub 分流</code>，在 URL 粘贴直链保存。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-purple-500/20 text-purple-300 border border-purple-500/30 text-xs font-bold flex items-center justify-center\">3</span><span class=\"text-xs font-bold text-white\">关联机场订阅生效</span></div><p class=\"text-[11px] text-slate-400\"> 在订阅列表找到你原有的机场订阅，<strong>右键点击</strong> -&gt; <strong>「启用扩展脚本」</strong> -&gt; 勾选 <code class=\"text-purple-300 font-mono\">SubHub 分流</code>，右键刷新订阅即可！ </p></div>", 2))
                          ], 512 /* NEED_PATCH */), [
                            [_vShow, clientRulesSubTab === 'verge']
                          ]),
                          _createCommentVNode(" Mihomo Party 步骤 "),
                          _withDirectives(_createElementVNode("div", _hoisted_516, [...(_cache[224] || (_cache[224] = [
                            _createStaticVNode("<div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-purple-500/20 text-purple-300 border border-purple-500/30 text-xs font-bold flex items-center justify-center\">1</span><span class=\"text-xs font-bold text-white\">进入覆写管理</span></div><p class=\"text-[11px] text-slate-400\"> 打开 <strong>Mihomo Party</strong> -&gt; 点击左侧 <strong>「覆写 / Overrides」</strong> 菜单。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-purple-500/20 text-purple-300 border border-purple-500/30 text-xs font-bold flex items-center justify-center\">2</span><span class=\"text-xs font-bold text-white\">添加远程脚本覆写</span></div><p class=\"text-[11px] text-slate-400\"> 点击右上角新建覆写 -&gt; 选择「JavaScript 远程脚本」 -&gt; 粘贴 SubHub 的 JS 直链并命名保存。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-purple-500/20 text-purple-300 border border-purple-500/30 text-xs font-bold flex items-center justify-center\">3</span><span class=\"text-xs font-bold text-white\">开启覆写并应用</span></div><p class=\"text-[11px] text-slate-400\"> 在覆写卡片上开启开关，客户端将自动为当前活动的机场配置注入完整的规则与策略组。 </p></div>", 3)
                          ]))], 512 /* NEED_PATCH */), [
                            [_vShow, clientRulesSubTab === 'mihomo_party']
                          ])
                        ]))
                      : _createCommentVNode("v-if", true),
                    _createCommentVNode(" ============================================================== "),
                    _createCommentVNode(" 专区 2 (云端模式): 🛰️ 全托管聚合订阅模式 (Smart Auto-Detect) "),
                    _createCommentVNode(" ============================================================== "),
                    (storageMode === 'cloud' && !currentUser.isGuest && clientCategory === 'subs')
                      ? (_openBlock(), _createElementBlock("div", _hoisted_517, [
                          _createCommentVNode(" 聚合订阅链接工具条 (云端模式显示直链) "),
                          _createElementVNode("div", _hoisted_518, [
                            _createElementVNode("div", _hoisted_519, [
                              _cache[226] || (_cache[226] = _createElementVNode("div", null, [
                                _createElementVNode("h3", { class: "text-sm font-bold text-cyan-300 flex items-center gap-1.5" }, [
                                  _createElementVNode("span", null, "🤖 通用智能自适应订阅直链 (Smart Auto-Detect)")
                                ]),
                                _createElementVNode("p", { class: "text-xs text-slate-400 mt-0.5" }, " SubHub 全权托管清洗节点并生成完整配置。填入客户端后将根据 User-Agent 自动交付对应格式。 ")
                              ], -1 /* CACHED */)),
                              _createElementVNode("button", {
                                onClick: copySmartSubUrl,
                                class: "bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white font-semibold text-xs px-4 py-2 rounded-xl shadow-lg shadow-cyan-500/25 transition-all flex items-center justify-center gap-1.5 cursor-pointer shrink-0"
                              }, [...(_cache[225] || (_cache[225] = [
                                _createElementVNode("span", null, "🤖 复制智能自适应直链", -1 /* CACHED */)
                              ]))], 8 /* PROPS */, _hoisted_520)
                            ]),
                            _createElementVNode("div", _hoisted_521, [
                              _createElementVNode("button", {
                                onClick: copyClashUrl,
                                class: "bg-slate-900 hover:bg-slate-800 border border-slate-800 p-2 rounded-xl text-left cursor-pointer transition-all"
                              }, [...(_cache[227] || (_cache[227] = [
                                _createElementVNode("div", { class: "text-[11px] font-bold text-cyan-400" }, "🌟 Clash YAML", -1 /* CACHED */),
                                _createElementVNode("div", { class: "text-[10px] text-slate-500" }, "Clash Verge / Mihomo", -1 /* CACHED */)
                              ]))], 8 /* PROPS */, _hoisted_522),
                              _createElementVNode("button", {
                                onClick: copyBase64Url,
                                class: "bg-slate-900 hover:bg-slate-800 border border-slate-800 p-2 rounded-xl text-left cursor-pointer transition-all"
                              }, [...(_cache[228] || (_cache[228] = [
                                _createElementVNode("div", { class: "text-[11px] font-bold text-emerald-400" }, "🍎 Base64 单节点", -1 /* CACHED */),
                                _createElementVNode("div", { class: "text-[10px] text-slate-500" }, "小火箭 / V2RayN", -1 /* CACHED */)
                              ]))], 8 /* PROPS */, _hoisted_523),
                              _createElementVNode("button", {
                                onClick: copySingBoxUrl,
                                class: "bg-slate-900 hover:bg-slate-800 border border-slate-800 p-2 rounded-xl text-left cursor-pointer transition-all"
                              }, [...(_cache[229] || (_cache[229] = [
                                _createElementVNode("div", { class: "text-[11px] font-bold text-amber-400" }, "📦 Sing-Box JSON", -1 /* CACHED */),
                                _createElementVNode("div", { class: "text-[10px] text-slate-500" }, "Sing-Box / NekoBox", -1 /* CACHED */)
                              ]))], 8 /* PROPS */, _hoisted_524),
                              _createElementVNode("button", {
                                onClick: copySurgeUrl,
                                class: "bg-slate-900 hover:bg-slate-800 border border-slate-800 p-2 rounded-xl text-left cursor-pointer transition-all"
                              }, [...(_cache[230] || (_cache[230] = [
                                _createElementVNode("div", { class: "text-[11px] font-bold text-rose-400" }, "⚡ Surge List", -1 /* CACHED */),
                                _createElementVNode("div", { class: "text-[10px] text-slate-500" }, "Policy-Path 列表", -1 /* CACHED */)
                              ]))], 8 /* PROPS */, _hoisted_525)
                            ])
                          ]),
                          _createCommentVNode(" 客户端子标签切换 "),
                          _createElementVNode("div", _hoisted_526, [
                            _createElementVNode("button", {
                              onClick: $event => (clientSubsSubTab = 'clash'),
                              class: _normalizeClass([clientSubsSubTab === 'clash' ? 'bg-cyan-500/20 text-cyan-300 font-bold border-cyan-500/40' : 'text-slate-400 hover:text-white border-transparent', "px-3.5 py-1.5 rounded-xl border transition-all cursor-pointer whitespace-nowrap"])
                            }, " 🌟 Clash Verge / Mihomo ", 10 /* CLASS, PROPS */, _hoisted_527),
                            _createElementVNode("button", {
                              onClick: $event => (clientSubsSubTab = 'shadowrocket'),
                              class: _normalizeClass([clientSubsSubTab === 'shadowrocket' ? 'bg-emerald-500/20 text-emerald-300 font-bold border-emerald-500/40' : 'text-slate-400 hover:text-white border-transparent', "px-3.5 py-1.5 rounded-xl border transition-all cursor-pointer whitespace-nowrap"])
                            }, " 🍎 Shadowrocket (小火箭) ", 10 /* CLASS, PROPS */, _hoisted_528),
                            _createElementVNode("button", {
                              onClick: $event => (clientSubsSubTab = 'singbox'),
                              class: _normalizeClass([clientSubsSubTab === 'singbox' ? 'bg-amber-500/20 text-amber-300 font-bold border-amber-500/40' : 'text-slate-400 hover:text-white border-transparent', "px-3.5 py-1.5 rounded-xl border transition-all cursor-pointer whitespace-nowrap"])
                            }, " 📦 Sing-Box / NekoBox ", 10 /* CLASS, PROPS */, _hoisted_529),
                            _createElementVNode("button", {
                              onClick: $event => (clientSubsSubTab = 'surge'),
                              class: _normalizeClass([clientSubsSubTab === 'surge' ? 'bg-rose-500/20 text-rose-300 font-bold border-rose-500/40' : 'text-slate-400 hover:text-white border-transparent', "px-3.5 py-1.5 rounded-xl border transition-all cursor-pointer whitespace-nowrap"])
                            }, " ⚡ Surge (Mac / iOS) ", 10 /* CLASS, PROPS */, _hoisted_530)
                          ]),
                          _createCommentVNode(" Clash Verge 订阅导入步骤 "),
                          _withDirectives(_createElementVNode("div", _hoisted_531, [
                            _createElementVNode("div", _hoisted_532, [
                              _cache[231] || (_cache[231] = _createElementVNode("div", { class: "flex items-center gap-2" }, [
                                _createElementVNode("span", { class: "w-6 h-6 rounded-full bg-cyan-500/20 text-cyan-300 border border-cyan-500/30 text-xs font-bold flex items-center justify-center" }, "1"),
                                _createElementVNode("span", { class: "text-xs font-bold text-white" }, "复制自适应订阅直链")
                              ], -1 /* CACHED */)),
                              _cache[232] || (_cache[232] = _createElementVNode("p", { class: "text-[11px] text-slate-400" }, "点击下方按钮复制 SubHub 的智能订阅直链：", -1 /* CACHED */)),
                              _createElementVNode("button", {
                                onClick: copySmartSubUrl,
                                class: "w-full py-2 bg-gradient-to-r from-cyan-500 to-blue-600 text-white rounded-xl text-xs font-semibold transition-all cursor-pointer"
                              }, " 复制订阅直链 ", 8 /* PROPS */, _hoisted_533)
                            ]),
                            _cache[233] || (_cache[233] = _createStaticVNode("<div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-cyan-500/20 text-cyan-300 border border-cyan-500/30 text-xs font-bold flex items-center justify-center\">2</span><span class=\"text-xs font-bold text-white\">新建并导入订阅</span></div><p class=\"text-[11px] text-slate-400\"> 在 <strong>Clash Verge Rev</strong> 中进入「订阅」页面 -&gt; 点击「新建」-&gt;「新建订阅」-&gt; 粘贴直链并点击保存。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-cyan-500/20 text-cyan-300 border border-cyan-500/30 text-xs font-bold flex items-center justify-center\">3</span><span class=\"text-xs font-bold text-white\">设为主配置并开启代理</span></div><p class=\"text-[11px] text-slate-400\"> 选中刚导入的 SubHub 订阅，点击「设为活动配置」，开启系统代理即可畅享聚合多机场智能分流。 </p></div>", 2))
                          ], 512 /* NEED_PATCH */), [
                            [_vShow, clientSubsSubTab === 'clash']
                          ]),
                          _createCommentVNode(" Shadowrocket 步骤 "),
                          _withDirectives(_createElementVNode("div", _hoisted_534, [
                            _createElementVNode("div", _hoisted_535, [
                              _cache[234] || (_cache[234] = _createElementVNode("div", { class: "flex items-center gap-2" }, [
                                _createElementVNode("span", { class: "w-6 h-6 rounded-full bg-emerald-500/20 text-emerald-300 border border-emerald-500/30 text-xs font-bold flex items-center justify-center" }, "1"),
                                _createElementVNode("span", { class: "text-xs font-bold text-white" }, "复制 Base64 节点列表")
                              ], -1 /* CACHED */)),
                              _cache[235] || (_cache[235] = _createElementVNode("p", { class: "text-[11px] text-slate-400" }, "点击下方按钮复制纯节点 Base64 订阅：", -1 /* CACHED */)),
                              _createElementVNode("button", {
                                onClick: copyBase64Url,
                                class: "w-full py-2 bg-emerald-600 hover:bg-emerald-500 text-white rounded-xl text-xs font-semibold transition-all cursor-pointer"
                              }, " 复制 Base64 订阅链接 ", 8 /* PROPS */, _hoisted_536)
                            ]),
                            _cache[236] || (_cache[236] = _createStaticVNode("<div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-emerald-500/20 text-emerald-300 border border-emerald-500/30 text-xs font-bold flex items-center justify-center\">2</span><span class=\"text-xs font-bold text-white\">小火箭添加订阅</span></div><p class=\"text-[11px] text-slate-400\"> 打开 <strong>Shadowrocket</strong>，点击首页右上角 <strong>「+」</strong> 号 -&gt; 类型选择 <strong>「Subscribe」</strong> -&gt; 在 URL 栏粘贴链接并保存。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-emerald-500/20 text-emerald-300 border border-emerald-500/30 text-xs font-bold flex items-center justify-center\">3</span><span class=\"text-xs font-bold text-white\">下拉刷新并连接</span></div><p class=\"text-[11px] text-slate-400\"> 在首页下拉刷新，即可查看到聚合清洗后的全部节点与流量看板；开启代理即可。 </p></div>", 2))
                          ], 512 /* NEED_PATCH */), [
                            [_vShow, clientSubsSubTab === 'shadowrocket']
                          ]),
                          _createCommentVNode(" Sing-Box 步骤 "),
                          _withDirectives(_createElementVNode("div", _hoisted_537, [
                            _createElementVNode("div", _hoisted_538, [
                              _cache[237] || (_cache[237] = _createElementVNode("div", { class: "flex items-center gap-2" }, [
                                _createElementVNode("span", { class: "w-6 h-6 rounded-full bg-amber-500/20 text-amber-300 border border-amber-500/30 text-xs font-bold flex items-center justify-center" }, "1"),
                                _createElementVNode("span", { class: "text-xs font-bold text-white" }, "复制 Sing-Box 配置直链")
                              ], -1 /* CACHED */)),
                              _cache[238] || (_cache[238] = _createElementVNode("p", { class: "text-[11px] text-slate-400" }, "点击下方按钮复制 Sing-Box JSON 配置直链：", -1 /* CACHED */)),
                              _createElementVNode("button", {
                                onClick: copySingBoxUrl,
                                class: "w-full py-2 bg-amber-600 hover:bg-amber-500 text-white rounded-xl text-xs font-semibold transition-all cursor-pointer"
                              }, " 复制 Sing-Box 直链 ", 8 /* PROPS */, _hoisted_539)
                            ]),
                            _cache[239] || (_cache[239] = _createStaticVNode("<div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-amber-500/20 text-amber-300 border border-amber-500/30 text-xs font-bold flex items-center justify-center\">2</span><span class=\"text-xs font-bold text-white\">客户端新建远程配置</span></div><p class=\"text-[11px] text-slate-400\"> 在 <strong>Sing-Box / NekoBox</strong> 中进入配置管理 -&gt; 点击「新建 / 添加」-&gt; 类型选择「Remote URL」-&gt; 粘贴直链。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-amber-500/20 text-amber-300 border border-amber-500/30 text-xs font-bold flex items-center justify-center\">3</span><span class=\"text-xs font-bold text-white\">保存并启动核心</span></div><p class=\"text-[11px] text-slate-400\"> 点击保存并更新配置，选择该配置文件启动代理核心。 </p></div>", 2))
                          ], 512 /* NEED_PATCH */), [
                            [_vShow, clientSubsSubTab === 'singbox']
                          ]),
                          _createCommentVNode(" Surge 步骤 "),
                          _withDirectives(_createElementVNode("div", _hoisted_540, [
                            _createElementVNode("div", _hoisted_541, [
                              _cache[240] || (_cache[240] = _createElementVNode("div", { class: "flex items-center gap-2" }, [
                                _createElementVNode("span", { class: "w-6 h-6 rounded-full bg-rose-500/20 text-rose-300 border border-rose-500/30 text-xs font-bold flex items-center justify-center" }, "1"),
                                _createElementVNode("span", { class: "text-xs font-bold text-white" }, "复制 Surge Proxy 列表直链")
                              ], -1 /* CACHED */)),
                              _cache[241] || (_cache[241] = _createElementVNode("p", { class: "text-[11px] text-slate-400" }, "点击下方按钮复制 Surge 策略列表直链：", -1 /* CACHED */)),
                              _createElementVNode("button", {
                                onClick: copySurgeUrl,
                                class: "w-full py-2 bg-rose-600 hover:bg-rose-500 text-white rounded-xl text-xs font-semibold transition-all cursor-pointer"
                              }, " 复制 Surge 规则链接 ", 8 /* PROPS */, _hoisted_542)
                            ]),
                            _cache[242] || (_cache[242] = _createStaticVNode("<div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-rose-500/20 text-rose-300 border border-rose-500/30 text-xs font-bold flex items-center justify-center\">2</span><span class=\"text-xs font-bold text-white\">配置 [Proxy Group]</span></div><p class=\"text-[11px] text-slate-400\"> 在 Surge 配置文件中的策略组下添加 <code class=\"text-rose-300 font-mono\">policy-path=直链URL</code> 外部策略集。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-rose-500/20 text-rose-300 border border-rose-500/30 text-xs font-bold flex items-center justify-center\">3</span><span class=\"text-xs font-bold text-white\">保存并重载 Surge</span></div><p class=\"text-[11px] text-slate-400\"> 保存配置后 Surge 将自动拉取策略集并注入分流列表中。 </p></div>", 2))
                          ], 512 /* NEED_PATCH */), [
                            [_vShow, clientSubsSubTab === 'surge']
                          ])
                        ]))
                      : _createCommentVNode("v-if", true),
                    _createCommentVNode(" ============================================================== "),
                    _createCommentVNode(" 浏览器本地模式专区 (已隐藏无效直链，聚焦一键下载与本地导入) "),
                    _createCommentVNode(" ============================================================== "),
                    ((storageMode === 'local' || currentUser.isGuest) && clientCategory !== 'faq')
                      ? (_openBlock(), _createElementBlock("div", _hoisted_543, [
                          _createCommentVNode(" 本地一键即时生成并下载卡片 (5大文件) "),
                          _createElementVNode("div", _hoisted_544, [
                            _createElementVNode("div", _hoisted_545, [
                              _cache[243] || (_cache[243] = _createStaticVNode("<div class=\"flex items-center gap-3\"><div class=\"w-10 h-10 rounded-xl bg-emerald-500/20 text-emerald-400 border border-emerald-500/30 flex items-center justify-center text-lg font-bold\"> 📥 </div><div><h3 class=\"text-sm font-bold text-white flex items-center gap-2\"><span>一键生成并下载客户端配置文件</span><span class=\"text-[10px] bg-emerald-500/10 text-emerald-300 border border-emerald-500/30 px-2 py-0.5 rounded-full font-mono font-normal\">服务端不落盘</span></h3><p class=\"text-xs text-slate-400\">点击下方按钮即可即时拉取节点并生成专属配置文件，直接下载保存至本地：</p></div></div>", 1)),
                              (currentUser.isGuest && systemSettings.allowRegistration)
                                ? (_openBlock(), _createElementBlock("button", {
                                    key: 0,
                                    onClick: $event => (showPromoteModal = true),
                                    class: "px-3.5 py-2 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white font-semibold rounded-xl text-xs shadow-lg shadow-cyan-500/20 transition-all cursor-pointer whitespace-nowrap"
                                  }, " ☁️ 升级为云端 24h 自动拉取 ", 8 /* PROPS */, _hoisted_546))
                                : _createCommentVNode("v-if", true)
                            ]),
                            _createElementVNode("div", _hoisted_547, [
                              _createElementVNode("button", {
                                onClick: $event => (downloadLocalCompiled('clash')),
                                disabled: !!compilingLocalTarget,
                                class: "bg-slate-900 hover:bg-slate-800 border border-cyan-500/30 hover:border-cyan-500/60 p-3 rounded-xl text-left cursor-pointer transition-all space-y-1"
                              }, [
                                _createElementVNode("div", _hoisted_549, [
                                  _cache[244] || (_cache[244] = _createElementVNode("span", null, "🌟 Clash / Mihomo", -1 /* CACHED */)),
                                  (compilingLocalTarget === 'clash')
                                    ? (_openBlock(), _createElementBlock("span", _hoisted_550, "⏳"))
                                    : _createCommentVNode("v-if", true)
                                ]),
                                _cache[245] || (_cache[245] = _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "下载 .yaml 配置文件", -1 /* CACHED */))
                              ], 8 /* PROPS */, _hoisted_548),
                              _createElementVNode("button", {
                                onClick: $event => (downloadLocalCompiled('singbox')),
                                disabled: !!compilingLocalTarget,
                                class: "bg-slate-900 hover:bg-slate-800 border border-amber-500/30 hover:border-amber-500/60 p-3 rounded-xl text-left cursor-pointer transition-all space-y-1"
                              }, [
                                _createElementVNode("div", _hoisted_552, [
                                  _cache[246] || (_cache[246] = _createElementVNode("span", null, "📦 Sing-Box / Neko", -1 /* CACHED */)),
                                  (compilingLocalTarget === 'singbox')
                                    ? (_openBlock(), _createElementBlock("span", _hoisted_553, "⏳"))
                                    : _createCommentVNode("v-if", true)
                                ]),
                                _cache[247] || (_cache[247] = _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "下载 .json 配置文件", -1 /* CACHED */))
                              ], 8 /* PROPS */, _hoisted_551),
                              _createElementVNode("button", {
                                onClick: $event => (downloadLocalCompiled('surge')),
                                disabled: !!compilingLocalTarget,
                                class: "bg-slate-900 hover:bg-slate-800 border border-rose-500/30 hover:border-rose-500/60 p-3 rounded-xl text-left cursor-pointer transition-all space-y-1"
                              }, [
                                _createElementVNode("div", _hoisted_555, [
                                  _cache[248] || (_cache[248] = _createElementVNode("span", null, "⚡ Surge 规则列表", -1 /* CACHED */)),
                                  (compilingLocalTarget === 'surge')
                                    ? (_openBlock(), _createElementBlock("span", _hoisted_556, "⏳"))
                                    : _createCommentVNode("v-if", true)
                                ]),
                                _cache[249] || (_cache[249] = _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "下载 .conf 规则文件", -1 /* CACHED */))
                              ], 8 /* PROPS */, _hoisted_554),
                              _createElementVNode("button", {
                                onClick: $event => (downloadLocalCompiled('base64')),
                                disabled: !!compilingLocalTarget,
                                class: "bg-slate-900 hover:bg-slate-800 border border-emerald-500/30 hover:border-emerald-500/60 p-3 rounded-xl text-left cursor-pointer transition-all space-y-1"
                              }, [
                                _createElementVNode("div", _hoisted_558, [
                                  _cache[250] || (_cache[250] = _createElementVNode("span", null, "🍎 Base64 节点", -1 /* CACHED */)),
                                  (compilingLocalTarget === 'base64')
                                    ? (_openBlock(), _createElementBlock("span", _hoisted_559, "⏳"))
                                    : _createCommentVNode("v-if", true)
                                ]),
                                _cache[251] || (_cache[251] = _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "下载 .txt 节点列表", -1 /* CACHED */))
                              ], 8 /* PROPS */, _hoisted_557),
                              _createElementVNode("button", {
                                onClick: $event => (downloadLocalCompiled('js')),
                                disabled: !!compilingLocalTarget,
                                class: "bg-slate-900 hover:bg-slate-800 border border-purple-500/30 hover:border-purple-500/60 p-3 rounded-xl text-left cursor-pointer transition-all space-y-1 col-span-2 sm:col-span-1"
                              }, [
                                _createElementVNode("div", _hoisted_561, [
                                  _cache[252] || (_cache[252] = _createElementVNode("span", null, "💻 JS 覆写脚本", -1 /* CACHED */)),
                                  (compilingLocalTarget === 'js')
                                    ? (_openBlock(), _createElementBlock("span", _hoisted_562, "⏳"))
                                    : _createCommentVNode("v-if", true)
                                ]),
                                _cache[253] || (_cache[253] = _createElementVNode("div", { class: "text-[10px] text-slate-400" }, "下载 .js 覆写脚本", -1 /* CACHED */))
                              ], 8 /* PROPS */, _hoisted_560)
                            ])
                          ]),
                          _createCommentVNode(" 客户端本地离线导入指南 "),
                          _createElementVNode("div", _hoisted_563, [
                            _cache[266] || (_cache[266] = _createElementVNode("div", { class: "flex items-center justify-between border-b border-slate-800 pb-2" }, [
                              _createElementVNode("h4", { class: "text-xs font-bold text-white flex items-center gap-1.5" }, [
                                _createElementVNode("span", null, "📖 各大客户端本地文件导入详细指引")
                              ]),
                              _createElementVNode("span", { class: "text-[10px] text-slate-400" }, "下载后可离线导入")
                            ], -1 /* CACHED */)),
                            _createCommentVNode(" 客户端切换小标签 "),
                            _createElementVNode("div", _hoisted_564, [
                              _createElementVNode("button", {
                                onClick: $event => (clientSubsSubTab = 'clash'),
                                class: _normalizeClass([clientSubsSubTab === 'clash' ? 'bg-cyan-500/20 text-cyan-300 font-bold border-cyan-500/40' : 'text-slate-400 hover:text-white border-transparent', "px-3.5 py-1.5 rounded-xl border transition-all cursor-pointer whitespace-nowrap"])
                              }, " 🌟 Clash Verge Rev / Mihomo Party ", 10 /* CLASS, PROPS */, _hoisted_565),
                              _createElementVNode("button", {
                                onClick: $event => (clientSubsSubTab = 'singbox'),
                                class: _normalizeClass([clientSubsSubTab === 'singbox' ? 'bg-amber-500/20 text-amber-300 font-bold border-amber-500/40' : 'text-slate-400 hover:text-white border-transparent', "px-3.5 py-1.5 rounded-xl border transition-all cursor-pointer whitespace-nowrap"])
                              }, " 📦 Sing-Box / NekoBox ", 10 /* CLASS, PROPS */, _hoisted_566),
                              _createElementVNode("button", {
                                onClick: $event => (clientSubsSubTab = 'shadowrocket'),
                                class: _normalizeClass([clientSubsSubTab === 'shadowrocket' ? 'bg-emerald-500/20 text-emerald-300 font-bold border-emerald-500/40' : 'text-slate-400 hover:text-white border-transparent', "px-3.5 py-1.5 rounded-xl border transition-all cursor-pointer whitespace-nowrap"])
                              }, " 🍎 Shadowrocket / 小火箭 ", 10 /* CLASS, PROPS */, _hoisted_567),
                              _createElementVNode("button", {
                                onClick: $event => (clientSubsSubTab = 'surge'),
                                class: _normalizeClass([clientSubsSubTab === 'surge' ? 'bg-rose-500/20 text-rose-300 font-bold border-rose-500/40' : 'text-slate-400 hover:text-white border-transparent', "px-3.5 py-1.5 rounded-xl border transition-all cursor-pointer whitespace-nowrap"])
                              }, " ⚡ Surge (Mac / iOS) ", 10 /* CLASS, PROPS */, _hoisted_568)
                            ]),
                            _createCommentVNode(" Clash Verge / Mihomo Party 本地导入步骤 "),
                            _withDirectives(_createElementVNode("div", _hoisted_569, [
                              _createElementVNode("div", _hoisted_570, [
                                _cache[255] || (_cache[255] = _createStaticVNode("<div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-cyan-500/20 text-cyan-300 border border-cyan-500/30 text-xs font-bold flex items-center justify-center\">1</span><span class=\"text-xs font-bold text-white\">下载 Clash YAML 文件</span></div><p class=\"text-[11px] text-slate-400\">点击上方按钮下载已合并清洗好的 <code class=\"text-cyan-300 font-mono\">clash_config.yaml</code> 文件。</p>", 2)),
                                _createElementVNode("button", {
                                  onClick: $event => (downloadLocalCompiled('clash')),
                                  disabled: !!compilingLocalTarget,
                                  class: "w-full py-2 bg-gradient-to-r from-cyan-500 to-blue-600 text-white rounded-xl text-xs font-semibold transition-all cursor-pointer flex items-center justify-center gap-1"
                                }, [...(_cache[254] || (_cache[254] = [
                                  _createElementVNode("span", null, "📥 立即下载 Clash YAML", -1 /* CACHED */)
                                ]))], 8 /* PROPS */, _hoisted_571)
                              ]),
                              _cache[256] || (_cache[256] = _createStaticVNode("<div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-cyan-500/20 text-cyan-300 border border-cyan-500/30 text-xs font-bold flex items-center justify-center\">2</span><span class=\"text-xs font-bold text-white\">客户端从本地文件导入</span></div><p class=\"text-[11px] text-slate-400 leading-relaxed\"> 打开 <strong>Clash Verge Rev</strong> 或 <strong>Mihomo Party</strong>，进入「订阅 / 配置」页面 -&gt; 点击右上角「新建 / 导入」-&gt; 选择<strong>「Local / 从本地文件导入」</strong>。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-cyan-500/20 text-cyan-300 border border-cyan-500/30 text-xs font-bold flex items-center justify-center\">3</span><span class=\"text-xs font-bold text-white\">选中并设为活动配置</span></div><p class=\"text-[11px] text-slate-400 leading-relaxed\"> 选择刚刚下载的 <code class=\"text-cyan-300 font-mono\">clash_config.yaml</code>，右键点击设为活动配置并开启系统代理即可！ </p></div>", 2))
                            ], 512 /* NEED_PATCH */), [
                              [_vShow, clientSubsSubTab === 'clash']
                            ]),
                            _createCommentVNode(" Sing-box 本地导入步骤 "),
                            _withDirectives(_createElementVNode("div", _hoisted_572, [
                              _createElementVNode("div", _hoisted_573, [
                                _cache[258] || (_cache[258] = _createStaticVNode("<div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-amber-500/20 text-amber-300 border border-amber-500/30 text-xs font-bold flex items-center justify-center\">1</span><span class=\"text-xs font-bold text-white\">下载 Sing-box JSON 文件</span></div><p class=\"text-[11px] text-slate-400\">点击上方按钮下载 <code class=\"text-amber-300 font-mono\">singbox_config.json</code> 完整配置文件。</p>", 2)),
                                _createElementVNode("button", {
                                  onClick: $event => (downloadLocalCompiled('singbox')),
                                  disabled: !!compilingLocalTarget,
                                  class: "w-full py-2 bg-amber-600 hover:bg-amber-500 text-white rounded-xl text-xs font-semibold transition-all cursor-pointer flex items-center justify-center gap-1"
                                }, [...(_cache[257] || (_cache[257] = [
                                  _createElementVNode("span", null, "📥 立即下载 Sing-box JSON", -1 /* CACHED */)
                                ]))], 8 /* PROPS */, _hoisted_574)
                              ]),
                              _cache[259] || (_cache[259] = _createStaticVNode("<div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-amber-500/20 text-amber-300 border border-amber-500/30 text-xs font-bold flex items-center justify-center\">2</span><span class=\"text-xs font-bold text-white\">导入到 Sing-Box / NekoBox</span></div><p class=\"text-[11px] text-slate-400 leading-relaxed\"> 打开 <strong>Sing-Box</strong> 或 <strong>NekoBox</strong> 客户端，进入配置管理 -&gt; 点击「导入」-&gt; 选择<strong>「从本地文件导入」</strong>。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-amber-500/20 text-amber-300 border border-amber-500/30 text-xs font-bold flex items-center justify-center\">3</span><span class=\"text-xs font-bold text-white\">保存并启动核心</span></div><p class=\"text-[11px] text-slate-400 leading-relaxed\"> 选择已导入的配置文件，启动 Sing-Box 代理核心即可。 </p></div>", 2))
                            ], 512 /* NEED_PATCH */), [
                              [_vShow, clientSubsSubTab === 'singbox']
                            ]),
                            _createCommentVNode(" Shadowrocket 本地导入步骤 "),
                            _withDirectives(_createElementVNode("div", _hoisted_575, [
                              _createElementVNode("div", _hoisted_576, [
                                _cache[261] || (_cache[261] = _createStaticVNode("<div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-emerald-500/20 text-emerald-300 border border-emerald-500/30 text-xs font-bold flex items-center justify-center\">1</span><span class=\"text-xs font-bold text-white\">下载 Base64 节点文件</span></div><p class=\"text-[11px] text-slate-400\">点击下载包含清洗后节点的 <code class=\"text-emerald-300 font-mono\">nodes_base64.txt</code> 文件。</p>", 2)),
                                _createElementVNode("button", {
                                  onClick: $event => (downloadLocalCompiled('base64')),
                                  disabled: !!compilingLocalTarget,
                                  class: "w-full py-2 bg-emerald-600 hover:bg-emerald-500 text-white rounded-xl text-xs font-semibold transition-all cursor-pointer flex items-center justify-center gap-1"
                                }, [...(_cache[260] || (_cache[260] = [
                                  _createElementVNode("span", null, "📥 立即下载 Base64 节点", -1 /* CACHED */)
                                ]))], 8 /* PROPS */, _hoisted_577)
                              ]),
                              _cache[262] || (_cache[262] = _createStaticVNode("<div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-emerald-500/20 text-emerald-300 border border-emerald-500/30 text-xs font-bold flex items-center justify-center\">2</span><span class=\"text-xs font-bold text-white\">导入到小火箭</span></div><p class=\"text-[11px] text-slate-400 leading-relaxed\"> 打开 <strong>Shadowrocket</strong>，点击首页右上角「+」-&gt; 选择「从文件导入」或直接全选复制 txt 内容并在小火箭中粘贴导入。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-emerald-500/20 text-emerald-300 border border-emerald-500/30 text-xs font-bold flex items-center justify-center\">3</span><span class=\"text-xs font-bold text-white\">开启连接</span></div><p class=\"text-[11px] text-slate-400 leading-relaxed\"> 节点导入后选择所需节点，开启顶部开关即可建立安全连接。 </p></div>", 2))
                            ], 512 /* NEED_PATCH */), [
                              [_vShow, clientSubsSubTab === 'shadowrocket']
                            ]),
                            _createCommentVNode(" Surge 本地导入步骤 "),
                            _withDirectives(_createElementVNode("div", _hoisted_578, [
                              _createElementVNode("div", _hoisted_579, [
                                _cache[264] || (_cache[264] = _createStaticVNode("<div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-rose-500/20 text-rose-300 border border-rose-500/30 text-xs font-bold flex items-center justify-center\">1</span><span class=\"text-xs font-bold text-white\">下载 Surge 规则列表</span></div><p class=\"text-[11px] text-slate-400\">点击下载 <code class=\"text-rose-300 font-mono\">surge_rules.conf</code> 策略列表文件。</p>", 2)),
                                _createElementVNode("button", {
                                  onClick: $event => (downloadLocalCompiled('surge')),
                                  disabled: !!compilingLocalTarget,
                                  class: "w-full py-2 bg-rose-600 hover:bg-rose-500 text-white rounded-xl text-xs font-semibold transition-all cursor-pointer flex items-center justify-center gap-1"
                                }, [...(_cache[263] || (_cache[263] = [
                                  _createElementVNode("span", null, "📥 立即下载 Surge 规则", -1 /* CACHED */)
                                ]))], 8 /* PROPS */, _hoisted_580)
                              ]),
                              _cache[265] || (_cache[265] = _createStaticVNode("<div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-rose-500/20 text-rose-300 border border-rose-500/30 text-xs font-bold flex items-center justify-center\">2</span><span class=\"text-xs font-bold text-white\">放入 Surge 配置目录</span></div><p class=\"text-[11px] text-slate-400 leading-relaxed\"> 将文件保存到 Surge 的配置文件夹下，在主配置中通过本地文件路径引用该 policy-path。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-2.5\"><div class=\"flex items-center gap-2\"><span class=\"w-6 h-6 rounded-full bg-rose-500/20 text-rose-300 border border-rose-500/30 text-xs font-bold flex items-center justify-center\">3</span><span class=\"text-xs font-bold text-white\">重载 Surge 配置</span></div><p class=\"text-[11px] text-slate-400 leading-relaxed\"> 重载 Surge 配置后即可立即加载完整的策略组和分流规则。 </p></div>", 2))
                            ], 512 /* NEED_PATCH */), [
                              [_vShow, clientSubsSubTab === 'surge']
                            ])
                          ])
                        ]))
                      : _createCommentVNode("v-if", true),
                    _createCommentVNode(" ============================================================== "),
                    _createCommentVNode(" 专区 3: ❓ 常见疑问 FAQ "),
                    _createCommentVNode(" ============================================================== "),
                    _withDirectives(_createElementVNode("div", _hoisted_581, [...(_cache[267] || (_cache[267] = [
                      _createStaticVNode("<div class=\"bg-slate-950 p-4 rounded-2xl border border-purple-500/25 space-y-1.5 md:col-span-2\"><div class=\"font-bold text-purple-300 flex items-center gap-1.5\"><span>❓ 「纯规则分流」和「全托管聚合订阅」我该选哪一个？</span></div><p class=\"text-slate-300 leading-relaxed\"> • <strong>纯规则分流（推荐）</strong>：适合你已有稳定机场，不想把机场节点导入第三方服务。只需在 Clash Verge Rev 中添加 JS 扩展脚本，即可零侵入为原订阅注入全套策略组、国内直连与防污染 DNS。<br> • <strong>全托管聚合订阅</strong>：适合你购买了多家机场，希望由 SubHub 把多份节点清洗去重、测速合并为一个统一的 Clash / 小火箭 / Sing-Box 订阅链接。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-purple-500/25 space-y-1.5 md:col-span-2\"><div class=\"font-bold text-purple-300 flex items-center gap-1.5\"><span>❓ 聚合订阅 URL 与纯规则分流 URL 是使用同一个 Token 吗？</span></div><p class=\"text-slate-300 leading-relaxed\"><strong>是的，统一使用此安全 Token。</strong> 每个 SubHub 用户拥有专属唯一的安全访问密钥（Token）。无论是全格式聚合订阅链接（<code class=\"text-cyan-300 font-mono\">/api/sub</code>）、Clash 订阅（<code class=\"text-cyan-300 font-mono\">/api/clash.yaml</code>）、Sing-Box 订阅（<code class=\"text-cyan-300 font-mono\">/api/sing-box.json</code>）还是纯规则分流覆写脚本（<code class=\"text-purple-300 font-mono\">/api/rules.js</code>），均使用此专属 Token 统一鉴权。当你点击「重置 Token」或修改到期时间时，所有关联的订阅和规则直链都会同步更新受控。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-1.5\"><div class=\"font-bold text-white flex items-center gap-1.5\"><span>❓ 拉取订阅提示 403 Forbidden？</span></div><p class=\"text-slate-400 leading-relaxed\"> 请检查 URL 后面的 <code class=\"text-cyan-400 font-mono\">?token=xxx</code> 参数是否与页面顶部一致；若设置了订阅到期日且已过有效期，服务端也会返回 403。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-1.5\"><div class=\"font-bold text-white flex items-center gap-1.5\"><span>❓ 手机端小火箭为什么没有进程分流？</span></div><p class=\"text-slate-400 leading-relaxed\"> 移动操作系统（iOS / Android）受系统沙盒限制不支持获取应用进程名（PROCESS-NAME）。SubHub 服务端具备 UA 自动感知，已为移动端自动精简剔除进程规则，保证规则完全兼容。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-1.5\"><div class=\"font-bold text-white flex items-center gap-1.5\"><span>❓ 如何实现规则或节点修改后即时同步？</span></div><p class=\"text-slate-400 leading-relaxed\"> 在 SubHub Web 端点击右上角「保存发布」后，服务端内存即刻热重载，客户端右键点击「刷新订阅」或「更新」即可秒级拉取到最新规则与节点。 </p></div><div class=\"bg-slate-950 p-4 rounded-2xl border border-slate-800 space-y-1.5\"><div class=\"font-bold text-white flex items-center gap-1.5\"><span>❓ 国内网站为什么会出现验证码或加载缓慢？</span></div><p class=\"text-slate-400 leading-relaxed\"> 请前往「🎨 规则分流」开启 <code class=\"text-cyan-400 font-mono\">GEOSITE, cn</code> 与 <code class=\"text-cyan-400 font-mono\">GEOIP, CN</code>，并确保 DNS 设置了国内高优先级 Nameservers（如 223.5.5.5）。 </p></div>", 6)
                    ]))], 512 /* NEED_PATCH */), [
                      [_vShow, clientCategory === 'faq']
                    ])
                  ])
                ], 512 /* NEED_PATCH */), [
                  [_vShow, activeTab === 'clients']
                ]),
                _createCommentVNode(" ========================================== "),
                _createCommentVNode(" Tab 4: 访问与运行审计日志 (Access & Audit Logs) "),
                _createCommentVNode(" ========================================== "),
                _withDirectives(_createElementVNode("div", _hoisted_582, [
                  _createElementVNode("div", _hoisted_583, [
                    _createElementVNode("div", _hoisted_584, [
                      _createElementVNode("div", _hoisted_585, [
                        _createElementVNode("h3", _hoisted_586, [
                          _cache[268] || (_cache[268] = _createElementVNode("span", null, "📋 平台访问与运行审计日志", -1 /* CACHED */)),
                          _createElementVNode("span", _hoisted_587, "留存 · " + _toDisplayString(logs.length) + " 条记录", 1 /* TEXT */)
                        ]),
                        _cache[269] || (_cache[269] = _createElementVNode("p", { class: "text-[11px] sm:text-xs text-slate-400" }, "记录客户端订阅拉取、手动刷新、配置发布与登录安全事件", -1 /* CACHED */))
                      ]),
                      _createElementVNode("div", _hoisted_588, [
                        _createElementVNode("button", {
                          onClick: loadLogs,
                          class: "bg-slate-800 hover:bg-slate-700 text-xs text-cyan-400 px-3.5 py-1.5 rounded-xl border border-slate-700 flex items-center gap-1.5 transition-all cursor-pointer"
                        }, [...(_cache[270] || (_cache[270] = [
                          _createElementVNode("svg", {
                            class: "w-3.5 h-3.5",
                            fill: "none",
                            stroke: "currentColor",
                            viewBox: "0 0 24 24"
                          }, [
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"
                            })
                          ], -1 /* CACHED */),
                          _createElementVNode("span", null, "刷新日志", -1 /* CACHED */)
                        ]))], 8 /* PROPS */, _hoisted_589),
                        (logs.length > 0)
                          ? (_openBlock(), _createElementBlock("button", {
                              key: 0,
                              onClick: clearLogs,
                              class: "bg-rose-500/10 hover:bg-rose-500/20 text-rose-400 border border-rose-500/30 text-xs px-3 py-1.5 rounded-xl transition-all cursor-pointer flex items-center gap-1"
                            }, [...(_cache[271] || (_cache[271] = [
                              _createElementVNode("svg", {
                                class: "w-3.5 h-3.5",
                                fill: "none",
                                stroke: "currentColor",
                                viewBox: "0 0 24 24"
                              }, [
                                _createElementVNode("path", {
                                  "stroke-linecap": "round",
                                  "stroke-linejoin": "round",
                                  "stroke-width": "2",
                                  d: "M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
                                })
                              ], -1 /* CACHED */),
                              _createElementVNode("span", null, "清空", -1 /* CACHED */)
                            ]))], 8 /* PROPS */, _hoisted_590))
                          : _createCommentVNode("v-if", true)
                      ])
                    ]),
                    _createCommentVNode(" 空状态 "),
                    (logs.length === 0)
                      ? (_openBlock(), _createElementBlock("div", _hoisted_591, [...(_cache[272] || (_cache[272] = [
                          _createElementVNode("div", { class: "text-4xl" }, "📭", -1 /* CACHED */),
                          _createElementVNode("div", { class: "text-sm font-semibold text-slate-300" }, "暂无日志记录", -1 /* CACHED */),
                          _createElementVNode("p", { class: "text-xs text-slate-500 max-w-md mx-auto leading-relaxed" }, " 当客户端请求订阅、在 Web 端保存发布规则，或手动刷新上游订阅时，系统会记录并持久化这些操作。 ", -1 /* CACHED */)
                        ]))]))
                      : (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
                          _createCommentVNode(" 日志列表 (桌面端大表格 + 移动端自适应卡片) "),
                          _createElementVNode("div", null, [
                            _createCommentVNode(" 移动端专属日志卡片列表 (block md:hidden) "),
                            _createElementVNode("div", _hoisted_592, [
                              (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(logs, (item) => {
                                return (_openBlock(), _createElementBlock("div", {
                                  key: item.id || item.time,
                                  class: "bg-slate-950/80 rounded-2xl border border-slate-800/80 p-3.5 space-y-2.5 shadow-sm"
                                }, [
                                  _createCommentVNode(" 顶部信息栏：类型、状态与时间 "),
                                  _createElementVNode("div", _hoisted_593, [
                                    _createElementVNode("div", _hoisted_594, [
                                      _createCommentVNode(" 类型 Badge "),
                                      ((item.type || '').includes('JS'))
                                        ? (_openBlock(), _createElementBlock("span", _hoisted_595, _toDisplayString(item.type), 1 /* TEXT */))
                                        : ((item.type || '').includes('Clash'))
                                          ? (_openBlock(), _createElementBlock("span", _hoisted_596, _toDisplayString(item.type), 1 /* TEXT */))
                                          : ((item.type || '').includes('智能'))
                                            ? (_openBlock(), _createElementBlock("span", _hoisted_597, _toDisplayString(item.type), 1 /* TEXT */))
                                            : ((item.type || '').includes('Base64'))
                                              ? (_openBlock(), _createElementBlock("span", _hoisted_598, _toDisplayString(item.type), 1 /* TEXT */))
                                              : ((item.type || '').includes('Sing-Box'))
                                                ? (_openBlock(), _createElementBlock("span", _hoisted_599, _toDisplayString(item.type), 1 /* TEXT */))
                                                : ((item.type || '').includes('Surge'))
                                                  ? (_openBlock(), _createElementBlock("span", _hoisted_600, _toDisplayString(item.type), 1 /* TEXT */))
                                                  : ((item.type || '').includes('同步'))
                                                    ? (_openBlock(), _createElementBlock("span", _hoisted_601, _toDisplayString(item.type), 1 /* TEXT */))
                                                    : ((item.type || '').includes('登录') || (item.type || '').includes('注册'))
                                                      ? (_openBlock(), _createElementBlock("span", _hoisted_602, _toDisplayString(item.type), 1 /* TEXT */))
                                                      : (_openBlock(), _createElementBlock("span", _hoisted_603, _toDisplayString(item.type || '🌐 订阅拉取'), 1 /* TEXT */)),
                                      _createCommentVNode(" 状态 Badge "),
                                      (!item.status || item.status === 200)
                                        ? (_openBlock(), _createElementBlock("span", _hoisted_604, " 200 OK "))
                                        : (item.status === 403)
                                          ? (_openBlock(), _createElementBlock("span", _hoisted_605, " 403 拒绝 "))
                                          : (_openBlock(), _createElementBlock("span", _hoisted_606, _toDisplayString(item.status) + " 异常 ", 1 /* TEXT */))
                                    ]),
                                    _createCommentVNode(" 时间 "),
                                    _createElementVNode("span", _hoisted_607, _toDisplayString(formatFullTime(item.time)), 1 /* TEXT */)
                                  ]),
                                  _createCommentVNode(" 客户端 IP "),
                                  _createElementVNode("div", _hoisted_608, [
                                    _cache[273] || (_cache[273] = _createElementVNode("span", { class: "text-slate-500 text-[11px]" }, "客户端 IP:", -1 /* CACHED */)),
                                    _createElementVNode("span", _hoisted_609, _toDisplayString(item.ip), 1 /* TEXT */)
                                  ]),
                                  _createCommentVNode(" 详细说明 "),
                                  (item.detail)
                                    ? (_openBlock(), _createElementBlock("div", _hoisted_610, _toDisplayString(item.detail), 1 /* TEXT */))
                                    : _createCommentVNode("v-if", true),
                                  _createCommentVNode(" 客户端标识 UA "),
                                  (item.ua)
                                    ? (_openBlock(), _createElementBlock("div", _hoisted_611, [
                                        _cache[274] || (_cache[274] = _createElementVNode("span", { class: "text-slate-500 select-none block mb-0.5 font-sans text-[9px]" }, "客户端标识 (UA):", -1 /* CACHED */)),
                                        _createTextVNode(" " + _toDisplayString(item.ua), 1 /* TEXT */)
                                      ]))
                                    : _createCommentVNode("v-if", true)
                                ]))
                              }), 128 /* KEYED_FRAGMENT */))
                            ]),
                            _createCommentVNode(" 桌面端宽表格 (hidden md:block) "),
                            _createElementVNode("div", _hoisted_612, [
                              _createElementVNode("table", _hoisted_613, [
                                _cache[275] || (_cache[275] = _createElementVNode("thead", null, [
                                  _createElementVNode("tr", { class: "text-slate-400 border-b border-slate-800 pb-2" }, [
                                    _createElementVNode("th", { class: "py-3 px-3 font-semibold whitespace-nowrap" }, "时间"),
                                    _createElementVNode("th", { class: "py-3 px-3 font-semibold whitespace-nowrap" }, "事件 / 接口类型"),
                                    _createElementVNode("th", { class: "py-3 px-3 font-semibold whitespace-nowrap" }, "状态"),
                                    _createElementVNode("th", { class: "py-3 px-3 font-semibold whitespace-nowrap" }, "客户端 IP"),
                                    _createElementVNode("th", { class: "py-3 px-3 font-semibold" }, "详细说明与客户端标识 (UA)")
                                  ])
                                ], -1 /* CACHED */)),
                                _createElementVNode("tbody", _hoisted_614, [
                                  (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(logs, (item) => {
                                    return (_openBlock(), _createElementBlock("tr", {
                                      key: item.id || item.time,
                                      class: "hover:bg-slate-800/30 transition-colors"
                                    }, [
                                      _createCommentVNode(" 时间 "),
                                      _createElementVNode("td", _hoisted_615, _toDisplayString(formatFullTime(item.time)), 1 /* TEXT */),
                                      _createCommentVNode(" 类型 Badge "),
                                      _createElementVNode("td", _hoisted_616, [
                                        ((item.type || '').includes('JS'))
                                          ? (_openBlock(), _createElementBlock("span", _hoisted_617, _toDisplayString(item.type), 1 /* TEXT */))
                                          : ((item.type || '').includes('Clash'))
                                            ? (_openBlock(), _createElementBlock("span", _hoisted_618, _toDisplayString(item.type), 1 /* TEXT */))
                                            : ((item.type || '').includes('智能'))
                                              ? (_openBlock(), _createElementBlock("span", _hoisted_619, _toDisplayString(item.type), 1 /* TEXT */))
                                              : ((item.type || '').includes('Base64'))
                                                ? (_openBlock(), _createElementBlock("span", _hoisted_620, _toDisplayString(item.type), 1 /* TEXT */))
                                                : ((item.type || '').includes('Sing-Box'))
                                                  ? (_openBlock(), _createElementBlock("span", _hoisted_621, _toDisplayString(item.type), 1 /* TEXT */))
                                                  : ((item.type || '').includes('Surge'))
                                                    ? (_openBlock(), _createElementBlock("span", _hoisted_622, _toDisplayString(item.type), 1 /* TEXT */))
                                                    : ((item.type || '').includes('同步'))
                                                      ? (_openBlock(), _createElementBlock("span", _hoisted_623, _toDisplayString(item.type), 1 /* TEXT */))
                                                      : ((item.type || '').includes('登录') || (item.type || '').includes('注册'))
                                                        ? (_openBlock(), _createElementBlock("span", _hoisted_624, _toDisplayString(item.type), 1 /* TEXT */))
                                                        : (_openBlock(), _createElementBlock("span", _hoisted_625, _toDisplayString(item.type || '🌐 订阅拉取'), 1 /* TEXT */))
                                      ]),
                                      _createCommentVNode(" 状态 "),
                                      _createElementVNode("td", _hoisted_626, [
                                        (!item.status || item.status === 200)
                                          ? (_openBlock(), _createElementBlock("span", _hoisted_627, " 200 OK "))
                                          : (item.status === 403)
                                            ? (_openBlock(), _createElementBlock("span", _hoisted_628, " 403 拒绝 "))
                                            : (_openBlock(), _createElementBlock("span", _hoisted_629, _toDisplayString(item.status) + " 异常 ", 1 /* TEXT */))
                                      ]),
                                      _createCommentVNode(" IP "),
                                      _createElementVNode("td", _hoisted_630, _toDisplayString(item.ip), 1 /* TEXT */),
                                      _createCommentVNode(" 详情与 UA "),
                                      _createElementVNode("td", _hoisted_631, [
                                        (item.detail)
                                          ? (_openBlock(), _createElementBlock("div", _hoisted_632, _toDisplayString(item.detail), 1 /* TEXT */))
                                          : _createCommentVNode("v-if", true),
                                        _createElementVNode("div", _hoisted_633, _toDisplayString(item.ua), 1 /* TEXT */)
                                      ])
                                    ]))
                                  }), 128 /* KEYED_FRAGMENT */))
                                ])
                              ])
                            ])
                          ])
                        ], 2112 /* STABLE_FRAGMENT, DEV_ROOT_FRAGMENT */))
                  ])
                ], 512 /* NEED_PATCH */), [
                  [_vShow, activeTab === 'logs']
                ]),
                _createCommentVNode(" ========================================== "),
                _createCommentVNode(" Tab 5: 系统设置与双轨制存储管理 (Settings & Dual-Track Storage) "),
                _createCommentVNode(" ========================================== "),
                _withDirectives(_createElementVNode("div", _hoisted_634, [
                  _createCommentVNode(" 💾 数据存储与隐私双轨制模式卡片 (Dual-Track Storage & Privacy Card) "),
                  _createElementVNode("div", _hoisted_635, [
                    _createElementVNode("div", _hoisted_636, [
                      _cache[278] || (_cache[278] = _createStaticVNode("<div class=\"flex items-center gap-3\"><div class=\"w-10 h-10 rounded-2xl bg-cyan-500/10 border border-cyan-500/30 flex items-center justify-center text-cyan-400 text-xl font-bold\"> 💾 </div><div><h3 class=\"text-base font-bold text-white flex items-center gap-2\"><span>数据存储与隐私模式（双轨制架构）</span><span class=\"text-[10px] font-mono bg-cyan-950 text-cyan-400 border border-cyan-500/30 px-2 py-0.5 rounded-full\"> Dual-Track Storage </span></h3><p class=\"text-xs text-slate-400\">登录账号保存到当前 SubHub 服务器，免登录访客仅保存在当前浏览器</p></div></div>", 1)),
                      _createCommentVNode(" 当前模式状态徽章 "),
                      _createElementVNode("div", null, [
                        (currentUser.isGuest)
                          ? (_openBlock(), _createElementBlock("span", _hoisted_637, [...(_cache[276] || (_cache[276] = [
                              _createElementVNode("span", { class: "w-2 h-2 rounded-full bg-emerald-400 animate-pulse" }, null, -1 /* CACHED */),
                              _createElementVNode("span", null, "🛡️ 浏览器本地持久化模式", -1 /* CACHED */)
                            ]))]))
                          : (_openBlock(), _createElementBlock("span", _hoisted_638, [...(_cache[277] || (_cache[277] = [
                              _createElementVNode("span", { class: "w-2 h-2 rounded-full bg-cyan-400" }, null, -1 /* CACHED */),
                              _createElementVNode("span", null, "☁️ 服务器同步模式 (独立用户 JSON)", -1 /* CACHED */)
                            ]))]))
                      ])
                    ]),
                    _createCommentVNode(" 模式选择双栏卡片 "),
                    _createElementVNode("div", _hoisted_639, [
                      _createCommentVNode(" 模式 A: 云端托管同步 "),
                      _createElementVNode("div", {
                        class: _normalizeClass([!currentUser.isGuest ? 'border-cyan-500/60 bg-cyan-950/20 shadow-lg shadow-cyan-500/10' : 'border-slate-800 bg-slate-950/80', "border rounded-2xl p-5 space-y-3 transition-all relative overflow-hidden"])
                      }, [
                        _createElementVNode("div", _hoisted_640, [
                          _cache[279] || (_cache[279] = _createElementVNode("div", { class: "flex items-center gap-2" }, [
                            _createElementVNode("span", { class: "text-xl" }, "☁️"),
                            _createElementVNode("span", { class: "font-bold text-sm text-white" }, "云端托管同步模式")
                          ], -1 /* CACHED */)),
                          (!currentUser.isGuest)
                            ? (_openBlock(), _createElementBlock("span", _hoisted_641, " 当前使用中 "))
                            : _createCommentVNode("v-if", true)
                        ]),
                        _cache[280] || (_cache[280] = _createElementVNode("p", { class: "text-xs text-slate-300 leading-relaxed" }, " 每个账号的订阅与规则保存在服务器独立 JSON 文件中。手机、电脑和软路由使用同一账号即可读取最新配置；同时编辑时会检测版本冲突。 ", -1 /* CACHED */)),
                        _cache[281] || (_cache[281] = _createElementVNode("div", { class: "text-[11px] text-cyan-400 font-mono flex items-center gap-1" }, [
                          _createElementVNode("span", null, "✓ 客户端自动拉取"),
                          _createTextVNode(" · "),
                          _createElementVNode("span", null, "✓ 多设备同步"),
                          _createTextVNode(" · "),
                          _createElementVNode("span", null, "✓ 租户文件隔离")
                        ], -1 /* CACHED */))
                      ], 2 /* CLASS */),
                      _createCommentVNode(" 模式 B: 浏览器本地模式 "),
                      _createElementVNode("div", {
                        class: _normalizeClass([currentUser.isGuest ? 'border-emerald-500/60 bg-emerald-950/20 shadow-lg shadow-emerald-500/10' : 'border-slate-800 bg-slate-950/80', "border rounded-2xl p-5 space-y-3 transition-all relative overflow-hidden"])
                      }, [
                        _createElementVNode("div", _hoisted_642, [
                          _cache[282] || (_cache[282] = _createElementVNode("div", { class: "flex items-center gap-2" }, [
                            _createElementVNode("span", { class: "text-xl" }, "🛡️"),
                            _createElementVNode("span", { class: "font-bold text-sm text-white" }, "浏览器本地模式")
                          ], -1 /* CACHED */)),
                          (currentUser.isGuest)
                            ? (_openBlock(), _createElementBlock("span", _hoisted_643, " 当前使用中 "))
                            : _createCommentVNode("v-if", true)
                        ]),
                        _cache[283] || (_cache[283] = _createElementVNode("p", { class: "text-xs text-slate-300 leading-relaxed" }, " 机场订阅与规则只在当前浏览器 LocalStorage 中持久化。生成文件或测速时会临时提交给当前 SubHub 服务端处理，但不会写入账号配置文件。 ", -1 /* CACHED */)),
                        _cache[284] || (_cache[284] = _createElementVNode("div", { class: "text-[11px] text-emerald-400 font-mono flex items-center gap-1" }, [
                          _createElementVNode("span", null, "✓ 服务端不落盘"),
                          _createTextVNode(" · "),
                          _createElementVNode("span", null, "✓ 免注册即开即用"),
                          _createTextVNode(" · "),
                          _createElementVNode("span", null, "✓ 临时编译下载")
                        ], -1 /* CACHED */))
                      ], 2 /* CLASS */)
                    ]),
                    _createCommentVNode(" 针对访客的升级云端提示 "),
                    (currentUser.isGuest && systemSettings.allowRegistration)
                      ? (_openBlock(), _createElementBlock("div", _hoisted_644, [
                          _cache[285] || (_cache[285] = _createElementVNode("div", { class: "space-y-0.5" }, [
                            _createElementVNode("div", { class: "font-bold text-cyan-300 flex items-center gap-1.5" }, [
                              _createElementVNode("span", null, "☁️ 想让手机客户端通过直链拉取更新？")
                            ]),
                            _createElementVNode("div", { class: "text-slate-400 text-[11px]" }, " 您可以随时注册一个账号，当前在浏览器配置好的所有订阅与规则将同步保存到服务器。 ")
                          ], -1 /* CACHED */)),
                          _createElementVNode("button", {
                            type: "button",
                            onClick: $event => (showPromoteModal = true),
                            class: "px-4 py-2 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white rounded-xl font-semibold shadow-lg shadow-cyan-500/20 transition-all cursor-pointer whitespace-nowrap"
                          }, " ☁️ 注册并同步至云端 ", 8 /* PROPS */, _hoisted_645)
                        ]))
                      : _createCommentVNode("v-if", true)
                  ]),
                  _createCommentVNode(" 浏览器本地模式 vs 账号云端托管功能边界对照卡片 "),
                  _cache[333] || (_cache[333] = _createStaticVNode("<div class=\"bg-slate-900 border border-slate-800 rounded-2xl p-6 shadow-xl space-y-4\"><div class=\"flex flex-col sm:flex-row sm:items-center justify-between gap-3 pb-4 border-b border-slate-800\"><div class=\"flex items-center gap-3\"><div class=\"w-10 h-10 rounded-2xl bg-gradient-to-tr from-cyan-500/10 to-emerald-500/10 border border-cyan-500/20 text-cyan-400 flex items-center justify-center text-xl font-bold\"> ⚖️ </div><div><h4 class=\"text-base font-bold text-white flex items-center gap-2\"><span>浏览器本地模式 vs 账号云端模式 功能边界规范</span><span class=\"text-[10px] font-mono bg-slate-950 text-cyan-400 px-2 py-0.5 rounded-full border border-slate-800 font-normal\"> Boundary Matrix </span></h4><p class=\"text-xs text-slate-400\">清晰界定两种模式在数据存储、隐私安全、多端自动拉取与跨机漫游上的能力边界</p></div></div></div><div class=\"overflow-x-auto\"><table class=\"w-full text-left text-xs border-collapse\"><thead><tr class=\"text-slate-400 border-b border-slate-800 bg-slate-950/80 font-semibold\"><th class=\"py-3 px-4 w-1/4\">功能与特性维度</th><th class=\"py-3 px-4 w-3/8 text-emerald-400 font-bold\">🛡️ 浏览器本地模式</th><th class=\"py-3 px-4 w-3/8 text-cyan-400 font-bold\">☁️ 账号服务器同步模式 (独立 JSON)</th></tr></thead><tbody class=\"divide-y divide-slate-800/60\"><tr class=\"hover:bg-slate-950/40 transition-colors\"><td class=\"py-3.5 px-4 font-semibold text-slate-200\">1. 账户体系与门槛</td><td class=\"py-3.5 px-4 text-emerald-300\"><span class=\"font-bold\">免注册即开即用</span>（0 账号生成、无需密码） </td><td class=\"py-3.5 px-4 text-slate-300\"> 需注册用户名并设置独立密码 </td></tr><tr class=\"hover:bg-slate-950/40 transition-colors\"><td class=\"py-3.5 px-4 font-semibold text-slate-200\">2. 数据存储位置</td><td class=\"py-3.5 px-4 text-emerald-300\"> 持久数据仅保存在当前浏览器 <code class=\"bg-slate-950 px-1.5 py-0.5 rounded font-mono text-[11px] text-emerald-400 border border-emerald-500/20\">LocalStorage</code>；编译和测速仍会临时请求服务器 </td><td class=\"py-3.5 px-4 text-cyan-300\"> VPS 磁盘持久化，每个账号使用独立 JSON 配置文件 </td></tr><tr class=\"hover:bg-slate-950/40 transition-colors\"><td class=\"py-3.5 px-4 font-semibold text-slate-200\">3. 隐私保护与云端留存</td><td class=\"py-3.5 px-4 text-emerald-300\"> 仅浏览器持久化；编译和测速请求由服务端临时处理、不写入账号配置 </td><td class=\"py-3.5 px-4 text-slate-300\"> 服务器明文 JSON；SubHub 管理员与主机管理员能够读取，备份属于敏感文件 </td></tr><tr class=\"hover:bg-slate-950/40 transition-colors\"><td class=\"py-3.5 px-4 font-semibold text-slate-200\">4. 手机/客户端 24h 自动静默更新</td><td class=\"py-3.5 px-4 text-slate-400\"><span class=\"text-rose-400 font-semibold\">❌ 不支持短直链定时拉取</span><br><span class=\"text-[11px] text-slate-500\">（需在浏览器生成并下载 YAML/JSON 手动导入客户端）</span></td><td class=\"py-3.5 px-4 text-emerald-400\"><span class=\"font-semibold text-emerald-400\">✅ 完整支持</span><br><span class=\"text-[11px] text-slate-300\">（Clash / Sing-box / 小火箭 24 小时后台静默定时拉取）</span></td></tr><tr class=\"hover:bg-slate-950/40 transition-colors\"><td class=\"py-3.5 px-4 font-semibold text-slate-200\">5. 跨设备多端漫游同步</td><td class=\"py-3.5 px-4 text-slate-400\"><span class=\"text-amber-400 font-semibold\">⚠️ 单机隔离</span><br><span class=\"text-[11px] text-slate-500\">（换设备浏览器需手动通过 JSON 备份导入/导出）</span></td><td class=\"py-3.5 px-4 text-emerald-400\"><span class=\"font-semibold text-emerald-400\">✅ 多设备读取同一服务器配置</span><br><span class=\"text-[11px] text-slate-300\">（登录或刷新时读取最新版；并发编辑会提示版本冲突，不做离线自动合并）</span></td></tr><tr class=\"hover:bg-slate-950/40 transition-colors\"><td class=\"py-3.5 px-4 font-semibold text-slate-200\">6. 分流规则/正则重命名/DNS</td><td class=\"py-3.5 px-4 text-emerald-400 font-semibold\">✅ 完整支持（GUI 规则库、国旗注入、去重）</td><td class=\"py-3.5 px-4 text-emerald-400 font-semibold\">✅ 完整支持（GUI 规则库、国旗注入、去重）</td></tr><tr class=\"hover:bg-slate-950/40 transition-colors\"><td class=\"py-3.5 px-4 font-semibold text-slate-200\">7. 节点真机握手延迟测速</td><td class=\"py-3.5 px-4 text-emerald-400 font-semibold\">✅ 提交到当前服务端执行真实 TCP 测速</td><td class=\"py-3.5 px-4 text-emerald-400 font-semibold\">✅ 由当前服务端执行即时 TCP 测速；无后台定时测速任务</td></tr><tr class=\"hover:bg-slate-950/40 transition-colors\"><td class=\"py-3.5 px-4 font-semibold text-slate-200\">8. 订阅配额与到期状态</td><td class=\"py-3.5 px-4 text-slate-400\"><span class=\"text-slate-500\">仅单次查看（不持久化历史用量日志）</span></td><td class=\"py-3.5 px-4 text-emerald-400\"><span class=\"font-semibold text-emerald-400\">✅ 拉取上游时更新配额与到期状态；不记录历史用量</span></td></tr><tr class=\"hover:bg-slate-950/40 transition-colors\"><td class=\"py-3.5 px-4 font-semibold text-slate-200\">9. 模式平滑迁移与升级</td><td class=\"py-3.5 px-4 text-cyan-300\"> 随时可点击「☁️ 注册并同步至云端」一秒升级 </td><td class=\"py-3.5 px-4 text-cyan-300\"> 可在设置页重置当前账号配置，不影响账号与其他租户 </td></tr></tbody></table></div></div>", 1)),
                  (!currentUser.isGuest)
                    ? (_openBlock(), _createElementBlock("div", _hoisted_646, [
                        _createElementVNode("div", _hoisted_647, [
                          _createElementVNode("div", _hoisted_648, [
                            _cache[288] || (_cache[288] = _createElementVNode("h3", { class: "text-sm font-bold text-rose-300" }, "重置当前账号的服务器配置", -1 /* CACHED */)),
                            _createElementVNode("p", _hoisted_649, [
                              _cache[286] || (_cache[286] = _createTextVNode(" 用全新的默认配置替换账号 ", -1 /* CACHED */)),
                              _createElementVNode("span", _hoisted_650, _toDisplayString(currentUser.username), 1 /* TEXT */),
                              _cache[287] || (_cache[287] = _createTextVNode(" 的订阅、规则和 Token。账号本身及其他用户数据不受影响。 ", -1 /* CACHED */))
                            ])
                          ]),
                          _createElementVNode("button", {
                            type: "button",
                            onClick: purgeCloudData,
                            disabled: purgingCloud,
                            class: "shrink-0 px-4 py-2 bg-rose-600 hover:bg-rose-500 disabled:opacity-50 text-white rounded-lg text-xs font-semibold transition-colors cursor-pointer"
                          }, _toDisplayString(purgingCloud ? '正在重置...' : '重置当前账号配置'), 9 /* TEXT, PROPS */, _hoisted_651)
                        ])
                      ]))
                    : _createCommentVNode("v-if", true),
                  (currentUser.role === 'admin')
                    ? (_openBlock(), _createElementBlock("div", _hoisted_652, [
                        _createElementVNode("div", _hoisted_653, [
                          _createCommentVNode(" 用户列表 "),
                          _createElementVNode("div", _hoisted_654, [
                            _createElementVNode("div", _hoisted_655, [
                              _cache[290] || (_cache[290] = _createElementVNode("div", null, [
                                _createElementVNode("h3", { class: "text-base font-bold text-white" }, "平台用户列表"),
                                _createElementVNode("p", { class: "text-xs text-slate-400" }, "每个用户拥有完全隔离的独立规则库与订阅链接")
                              ], -1 /* CACHED */)),
                              _createElementVNode("button", {
                                onClick: loadAdminUsers,
                                disabled: loadingUsers,
                                class: "bg-slate-800 hover:bg-slate-700 text-xs text-cyan-400 px-3.5 py-1.5 rounded-xl border border-slate-700 transition-all cursor-pointer flex items-center gap-1.5"
                              }, [
                                loadingUsers
                                  ? (_openBlock(), _createElementBlock("svg", _hoisted_657, [...(_cache[289] || (_cache[289] = [
                                      _createElementVNode("circle", {
                                        class: "opacity-25",
                                        cx: "12",
                                        cy: "12",
                                        r: "10",
                                        stroke: "currentColor",
                                        "stroke-width": "4"
                                      }, null, -1 /* CACHED */),
                                      _createElementVNode("path", {
                                        class: "opacity-75",
                                        fill: "currentColor",
                                        d: "M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                                      }, null, -1 /* CACHED */)
                                    ]))]))
                                  : _createCommentVNode("v-if", true),
                                _createElementVNode("span", null, _toDisplayString(loadingUsers ? '加载中...' : '刷新'), 1 /* TEXT */)
                              ], 8 /* PROPS */, _hoisted_656)
                            ]),
                            _createCommentVNode(" 桌面端表格视图 (md 及以上) "),
                            _createElementVNode("div", _hoisted_658, [
                              _createElementVNode("table", _hoisted_659, [
                                _cache[294] || (_cache[294] = _createElementVNode("thead", null, [
                                  _createElementVNode("tr", { class: "text-slate-400 border-b border-slate-800 font-medium" }, [
                                    _createElementVNode("th", { class: "py-2.5 px-3" }, "用户名"),
                                    _createElementVNode("th", { class: "py-2.5 px-3" }, "角色"),
                                    _createElementVNode("th", { class: "py-2.5 px-3" }, "账号状态"),
                                    _createElementVNode("th", { class: "py-2.5 px-3" }, "到期状态"),
                                    _createElementVNode("th", { class: "py-2.5 px-3 text-right" }, "操作")
                                  ])
                                ], -1 /* CACHED */)),
                                _createElementVNode("tbody", _hoisted_660, [
                                  (adminUsers.length === 0)
                                    ? (_openBlock(), _createElementBlock("tr", _hoisted_661, [
                                        _createElementVNode("td", _hoisted_662, [
                                          loadingUsers
                                            ? (_openBlock(), _createElementBlock("div", _hoisted_663, [...(_cache[291] || (_cache[291] = [
                                                _createElementVNode("svg", {
                                                  class: "animate-spin h-4 w-4",
                                                  fill: "none",
                                                  viewBox: "0 0 24 24"
                                                }, [
                                                  _createElementVNode("circle", {
                                                    class: "opacity-25",
                                                    cx: "12",
                                                    cy: "12",
                                                    r: "10",
                                                    stroke: "currentColor",
                                                    "stroke-width": "4"
                                                  }),
                                                  _createElementVNode("path", {
                                                    class: "opacity-75",
                                                    fill: "currentColor",
                                                    d: "M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                                                  })
                                                ], -1 /* CACHED */),
                                                _createElementVNode("span", null, "正在加载用户列表...", -1 /* CACHED */)
                                              ]))]))
                                            : (_openBlock(), _createElementBlock("div", _hoisted_664, [
                                                _cache[292] || (_cache[292] = _createElementVNode("div", null, "暂无平台用户数据", -1 /* CACHED */)),
                                                _createElementVNode("button", {
                                                  onClick: loadAdminUsers,
                                                  class: "text-xs text-cyan-400 hover:underline cursor-pointer"
                                                }, "点击刷新重试", 8 /* PROPS */, _hoisted_665)
                                              ]))
                                        ])
                                      ]))
                                    : _createCommentVNode("v-if", true),
                                  (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(adminUsers, (u) => {
                                    return (_openBlock(), _createElementBlock("tr", {
                                      key: u.username,
                                      class: _normalizeClass(["hover:bg-slate-800/30", { 'opacity-60 bg-rose-950/10': u.disabled }])
                                    }, [
                                      _createElementVNode("td", _hoisted_666, [
                                        _createElementVNode("span", null, _toDisplayString(u.username), 1 /* TEXT */),
                                        (u.username === currentUser.username)
                                          ? (_openBlock(), _createElementBlock("span", _hoisted_667, "自己"))
                                          : _createCommentVNode("v-if", true),
                                        (u.disabled)
                                          ? (_openBlock(), _createElementBlock("span", _hoisted_668, "已封禁"))
                                          : _createCommentVNode("v-if", true)
                                      ]),
                                      _createElementVNode("td", _hoisted_669, [
                                        (u.username !== currentUser.username)
                                          ? _withDirectives((_openBlock(), _createElementBlock("select", {
                                              key: 0,
                                              "onUpdate:modelValue": $event => ((u.role) = $event),
                                              onChange: $event => (updateUserRole(u)),
                                              class: "bg-slate-950 border border-slate-800 rounded-lg px-2 py-1 text-[11px] font-sans text-white focus:outline-none focus:border-cyan-500 cursor-pointer",
                                              title: "点击修改该用户的权限角色"
                                            }, [...(_cache[293] || (_cache[293] = [
                                              _createElementVNode("option", { value: "user" }, "👤 普通用户 (个人规则)", -1 /* CACHED */),
                                              _createElementVNode("option", { value: "admin" }, "👑 管理员 (全权管理)", -1 /* CACHED */)
                                            ]))], 40 /* PROPS, NEED_HYDRATION */, _hoisted_670)), [
                                              [_vModelSelect, u.role]
                                            ])
                                          : (_openBlock(), _createElementBlock("span", _hoisted_671, " 👑 当前管理员 "))
                                      ]),
                                      _createElementVNode("td", _hoisted_672, [
                                        (u.disabled)
                                          ? (_openBlock(), _createElementBlock("div", _hoisted_673, [
                                              _createElementVNode("span", _hoisted_674, [
                                                _createElementVNode("span", null, "🔴 " + _toDisplayString(u.disabledUntil ? '临时禁用' : '永久禁用'), 1 /* TEXT */)
                                              ]),
                                              (u.disabledUntil)
                                                ? (_openBlock(), _createElementBlock("div", {
                                                    key: 0,
                                                    class: "text-[10px] text-amber-300 font-mono flex items-center gap-1",
                                                    title: '解禁时间: ' + formatFullTime(u.disabledUntil)
                                                  }, [
                                                    _createElementVNode("span", null, "⏱️ " + _toDisplayString(formatBanCountdown(u.disabledUntil)), 1 /* TEXT */)
                                                  ], 8 /* PROPS */, _hoisted_675))
                                                : _createCommentVNode("v-if", true),
                                              (u.disabledReason)
                                                ? (_openBlock(), _createElementBlock("div", {
                                                    key: 1,
                                                    class: "text-[10px] text-slate-400 truncate max-w-[140px]",
                                                    title: '禁用原因: ' + u.disabledReason
                                                  }, " 📝 " + _toDisplayString(u.disabledReason), 9 /* TEXT, PROPS */, _hoisted_676))
                                                : _createCommentVNode("v-if", true)
                                            ]))
                                          : (_openBlock(), _createElementBlock("span", _hoisted_677, " 🟢 正常 "))
                                      ]),
                                      _createElementVNode("td", _hoisted_678, [
                                        (u.tokenExpiresAt)
                                          ? (_openBlock(), _createElementBlock("span", _hoisted_679, "到期: " + _toDisplayString(formatDate(u.tokenExpiresAt)), 1 /* TEXT */))
                                          : (_openBlock(), _createElementBlock("span", _hoisted_680, "永久有效"))
                                      ]),
                                      _createElementVNode("td", _hoisted_681, [
                                        (u.username !== currentUser.username && u.disabled)
                                          ? (_openBlock(), _createElementBlock("button", {
                                              key: 0,
                                              onClick: $event => (unbanUser(u)),
                                              class: "text-xs text-emerald-400 hover:text-emerald-300 font-semibold cursor-pointer"
                                            }, " 🟢 解禁启用 ", 8 /* PROPS */, _hoisted_682))
                                          : _createCommentVNode("v-if", true),
                                        (u.username !== currentUser.username && !u.disabled)
                                          ? (_openBlock(), _createElementBlock("button", {
                                              key: 1,
                                              onClick: $event => (openBanModal(u)),
                                              class: "text-xs text-amber-400 hover:text-amber-300 cursor-pointer"
                                            }, " 🚫 禁用 ", 8 /* PROPS */, _hoisted_683))
                                          : _createCommentVNode("v-if", true),
                                        _createElementVNode("button", {
                                          onClick: $event => (openAdminResetPwdModal(u.username)),
                                          class: "text-xs text-cyan-400 hover:text-cyan-300 cursor-pointer"
                                        }, " 重置密码 ", 8 /* PROPS */, _hoisted_684),
                                        (u.username !== currentUser.username)
                                          ? (_openBlock(), _createElementBlock("button", {
                                              key: 2,
                                              onClick: $event => (resetUserConfig(u.username)),
                                              class: "text-xs text-slate-400 hover:text-amber-300 cursor-pointer",
                                              title: "清空该用户的所有订阅与规则数据"
                                            }, " 清空数据 ", 8 /* PROPS */, _hoisted_685))
                                          : _createCommentVNode("v-if", true),
                                        (u.username !== currentUser.username)
                                          ? (_openBlock(), _createElementBlock("button", {
                                              key: 3,
                                              onClick: $event => (deleteUser(u.username)),
                                              class: "text-xs text-rose-400 hover:text-rose-300 cursor-pointer"
                                            }, " 删除 ", 8 /* PROPS */, _hoisted_686))
                                          : _createCommentVNode("v-if", true)
                                      ])
                                    ], 2 /* CLASS */))
                                  }), 128 /* KEYED_FRAGMENT */))
                                ])
                              ])
                            ]),
                            _createCommentVNode(" 移动端专属用户卡片列表 (md:hidden) "),
                            _createElementVNode("div", _hoisted_687, [
                              (adminUsers.length === 0)
                                ? (_openBlock(), _createElementBlock("div", _hoisted_688, [
                                    loadingUsers
                                      ? (_openBlock(), _createElementBlock("div", _hoisted_689, [...(_cache[295] || (_cache[295] = [
                                          _createElementVNode("svg", {
                                            class: "animate-spin h-4 w-4",
                                            fill: "none",
                                            viewBox: "0 0 24 24"
                                          }, [
                                            _createElementVNode("circle", {
                                              class: "opacity-25",
                                              cx: "12",
                                              cy: "12",
                                              r: "10",
                                              stroke: "currentColor",
                                              "stroke-width": "4"
                                            }),
                                            _createElementVNode("path", {
                                              class: "opacity-75",
                                              fill: "currentColor",
                                              d: "M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                                            })
                                          ], -1 /* CACHED */),
                                          _createElementVNode("span", null, "正在加载用户列表...", -1 /* CACHED */)
                                        ]))]))
                                      : (_openBlock(), _createElementBlock("div", _hoisted_690, "暂无平台用户数据"))
                                  ]))
                                : _createCommentVNode("v-if", true),
                              (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(adminUsers, (u) => {
                                return (_openBlock(), _createElementBlock("div", {
                                  key: u.username,
                                  class: _normalizeClass(["bg-slate-950 p-3.5 rounded-xl border border-slate-800 space-y-2.5", { 'opacity-70 border-rose-500/30 bg-rose-950/10': u.disabled }])
                                }, [
                                  _createElementVNode("div", _hoisted_691, [
                                    _createElementVNode("div", _hoisted_692, [
                                      _createElementVNode("span", _hoisted_693, _toDisplayString(u.username), 1 /* TEXT */),
                                      (u.username === currentUser.username)
                                        ? (_openBlock(), _createElementBlock("span", _hoisted_694, "当前"))
                                        : _createCommentVNode("v-if", true),
                                      (u.disabled)
                                        ? (_openBlock(), _createElementBlock("span", _hoisted_695, "封禁"))
                                        : _createCommentVNode("v-if", true)
                                    ]),
                                    _createCommentVNode(" 角色选择 "),
                                    _createElementVNode("div", null, [
                                      (u.username !== currentUser.username)
                                        ? _withDirectives((_openBlock(), _createElementBlock("select", {
                                            key: 0,
                                            "onUpdate:modelValue": $event => ((u.role) = $event),
                                            onChange: $event => (updateUserRole(u)),
                                            class: "bg-slate-900 border border-slate-700 rounded-lg px-2 py-1 text-xs text-white focus:outline-none focus:border-cyan-500"
                                          }, [...(_cache[296] || (_cache[296] = [
                                            _createElementVNode("option", { value: "user" }, "👤 普通用户", -1 /* CACHED */),
                                            _createElementVNode("option", { value: "admin" }, "👑 管理员", -1 /* CACHED */)
                                          ]))], 40 /* PROPS, NEED_HYDRATION */, _hoisted_696)), [
                                            [_vModelSelect, u.role]
                                          ])
                                        : (_openBlock(), _createElementBlock("span", _hoisted_697, " 👑 管理员 "))
                                    ])
                                  ]),
                                  _createCommentVNode(" 状态与到期日 "),
                                  _createElementVNode("div", _hoisted_698, [
                                    _createElementVNode("div", null, [
                                      (u.disabled)
                                        ? (_openBlock(), _createElementBlock("span", _hoisted_699, " 🔴 " + _toDisplayString(u.disabledUntil ? '临时禁用 (' + formatBanCountdown(u.disabledUntil) + ')' : '永久禁用'), 1 /* TEXT */))
                                        : (_openBlock(), _createElementBlock("span", _hoisted_700, "🟢 状态正常"))
                                    ]),
                                    _createElementVNode("div", _hoisted_701, [
                                      (u.tokenExpiresAt)
                                        ? (_openBlock(), _createElementBlock("span", _hoisted_702, "到期: " + _toDisplayString(formatDate(u.tokenExpiresAt)), 1 /* TEXT */))
                                        : (_openBlock(), _createElementBlock("span", _hoisted_703, "永久有效"))
                                    ])
                                  ]),
                                  _createCommentVNode(" 操作按钮行 "),
                                  _createElementVNode("div", _hoisted_704, [
                                    (u.username !== currentUser.username && u.disabled)
                                      ? (_openBlock(), _createElementBlock("button", {
                                          key: 0,
                                          onClick: $event => (unbanUser(u)),
                                          class: "flex-1 py-1 bg-emerald-500/20 hover:bg-emerald-500/30 text-emerald-300 border border-emerald-500/30 rounded-lg text-xs font-semibold cursor-pointer text-center"
                                        }, " 🟢 解禁 ", 8 /* PROPS */, _hoisted_705))
                                      : _createCommentVNode("v-if", true),
                                    (u.username !== currentUser.username && !u.disabled)
                                      ? (_openBlock(), _createElementBlock("button", {
                                          key: 1,
                                          onClick: $event => (openBanModal(u)),
                                          class: "flex-1 py-1 bg-amber-500/20 hover:bg-amber-500/30 text-amber-300 border border-amber-500/30 rounded-lg text-xs font-semibold cursor-pointer text-center"
                                        }, " 🚫 禁用 ", 8 /* PROPS */, _hoisted_706))
                                      : _createCommentVNode("v-if", true),
                                    _createElementVNode("button", {
                                      onClick: $event => (openAdminResetPwdModal(u.username)),
                                      class: "flex-1 py-1 bg-slate-800 hover:bg-slate-700 text-cyan-300 border border-slate-700 rounded-lg text-xs font-medium cursor-pointer text-center"
                                    }, " 🔑 重置密码 ", 8 /* PROPS */, _hoisted_707),
                                    (u.username !== currentUser.username)
                                      ? (_openBlock(), _createElementBlock("button", {
                                          key: 2,
                                          onClick: $event => (resetUserConfig(u.username)),
                                          class: "px-2 py-1 bg-amber-500/10 hover:bg-amber-500/20 text-amber-300 border border-amber-500/20 rounded-lg text-xs cursor-pointer text-center",
                                          title: "清空重置该用户数据"
                                        }, " 🧹 ", 8 /* PROPS */, _hoisted_708))
                                      : _createCommentVNode("v-if", true),
                                    (u.username !== currentUser.username)
                                      ? (_openBlock(), _createElementBlock("button", {
                                          key: 3,
                                          onClick: $event => (deleteUser(u.username)),
                                          class: "px-2.5 py-1 bg-rose-500/10 hover:bg-rose-500/20 text-rose-400 border border-rose-500/20 rounded-lg text-xs cursor-pointer text-center"
                                        }, " 🗑️ ", 8 /* PROPS */, _hoisted_709))
                                      : _createCommentVNode("v-if", true)
                                  ])
                                ], 2 /* CLASS */))
                              }), 128 /* KEYED_FRAGMENT */))
                            ])
                          ]),
                          _createCommentVNode(" 创建新用户 "),
                          _createElementVNode("div", _hoisted_710, [
                            _cache[304] || (_cache[304] = _createElementVNode("h3", { class: "text-base font-bold text-white flex items-center gap-2" }, [
                              _createElementVNode("span", null, "➕ 创建新用户")
                            ], -1 /* CACHED */)),
                            _createElementVNode("form", {
                              onSubmit: _withModifiers(createUser, ["prevent"]),
                              class: "space-y-3.5"
                            }, [
                              _createElementVNode("div", null, [
                                _cache[297] || (_cache[297] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1" }, "用户名", -1 /* CACHED */)),
                                _withDirectives(_createElementVNode("input", {
                                  "onUpdate:modelValue": $event => ((newUser.username) = $event),
                                  type: "text",
                                  placeholder: "如 alice / bob",
                                  minlength: "3",
                                  maxlength: "64",
                                  pattern: "[A-Za-z0-9_@.-]+",
                                  class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white focus:outline-none focus:border-cyan-500",
                                  required: ""
                                }, null, 8 /* PROPS */, _hoisted_712), [
                                  [_vModelText, newUser.username]
                                ])
                              ]),
                              _createElementVNode("div", null, [
                                _cache[298] || (_cache[298] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1" }, "初始密码", -1 /* CACHED */)),
                                _withDirectives(_createElementVNode("input", {
                                  "onUpdate:modelValue": $event => ((newUser.password) = $event),
                                  type: "password",
                                  placeholder: "至少12位",
                                  maxlength: "72",
                                  class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white focus:outline-none focus:border-cyan-500",
                                  required: ""
                                }, null, 8 /* PROPS */, _hoisted_713), [
                                  [_vModelText, newUser.password]
                                ])
                              ]),
                              _createElementVNode("div", null, [
                                _cache[302] || (_cache[302] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1" }, "用户角色", -1 /* CACHED */)),
                                _withDirectives(_createElementVNode("select", {
                                  "onUpdate:modelValue": $event => ((newUser.role) = $event),
                                  class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white focus:outline-none focus:border-cyan-500"
                                }, [...(_cache[299] || (_cache[299] = [
                                  _createElementVNode("option", { value: "user" }, "普通用户 (仅管理个人规则)", -1 /* CACHED */),
                                  _createElementVNode("option", { value: "admin" }, "超级管理员 (拥有全站管理权限)", -1 /* CACHED */)
                                ]))], 8 /* PROPS */, _hoisted_714), [
                                  [_vModelSelect, newUser.role]
                                ]),
                                _createCommentVNode(" 角色权限即时提示 "),
                                (newUser.role === 'admin')
                                  ? (_openBlock(), _createElementBlock("div", _hoisted_715, [...(_cache[300] || (_cache[300] = [
                                      _createElementVNode("div", { class: "font-bold text-amber-300 flex items-center gap-1.5" }, [
                                        _createElementVNode("span", null, "👑 超级管理员权限")
                                      ], -1 /* CACHED */),
                                      _createElementVNode("p", { class: "text-amber-200/80 leading-relaxed text-[10px]" }, " 拥有全站最高权限：用户全生命周期增删改禁、全量快照备份与恢复。程序升级、域名和 HTTPS 由部署环境管理。 ", -1 /* CACHED */)
                                    ]))]))
                                  : (_openBlock(), _createElementBlock("div", _hoisted_716, [...(_cache[301] || (_cache[301] = [
                                      _createElementVNode("div", { class: "font-bold text-cyan-400 flex items-center gap-1.5" }, [
                                        _createElementVNode("span", null, "👤 普通用户权限")
                                      ], -1 /* CACHED */),
                                      _createElementVNode("p", { class: "text-slate-400 leading-relaxed text-[10px]" }, " 分配独立数据沙箱：拥有私有订阅源、个性化分流规则、专属客户端直链与流量看板；无权访问用户管理与系统级设置。 ", -1 /* CACHED */)
                                    ]))]))
                              ]),
                              _cache[303] || (_cache[303] = _createElementVNode("button", {
                                type: "submit",
                                class: "w-full bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white font-semibold py-2.5 rounded-xl text-xs shadow-lg shadow-cyan-500/20 transition-all cursor-pointer"
                              }, " 立即创建用户 ", -1 /* CACHED */))
                            ], 40 /* PROPS, NEED_HYDRATION */, _hoisted_711)
                          ])
                        ]),
                        _createCommentVNode(" 平台用户权限边界对照指南卡片 (Permission Boundary Matrix) "),
                        _cache[331] || (_cache[331] = _createStaticVNode("<div class=\"bg-slate-900 border border-slate-800 rounded-2xl p-5 shadow-xl space-y-4\"><div class=\"flex items-center justify-between pb-3 border-b border-slate-800\"><div class=\"flex items-center gap-2.5\"><div class=\"w-8 h-8 rounded-xl bg-cyan-500/10 border border-cyan-500/20 text-cyan-400 flex items-center justify-center text-sm font-bold\"> 🛡️ </div><div><h4 class=\"text-sm font-bold text-white\">平台用户角色与权限边界规范</h4><p class=\"text-[11px] text-slate-400\">严格的多租户数据隔离体系，确保各用户私有订阅与规则互不干扰</p></div></div><span class=\"text-[10px] font-mono bg-slate-950 text-cyan-400 px-2.5 py-1 rounded-full border border-slate-800\"> Multi-Tenant RBAC </span></div><div class=\"grid grid-cols-1 md:grid-cols-2 gap-4\"><!-- 普通用户权限卡片 --><div class=\"bg-slate-950/80 border border-slate-800 rounded-xl p-4 space-y-3\"><div class=\"flex items-center justify-between\"><div class=\"flex items-center gap-2\"><span class=\"text-sm\">👤</span><span class=\"font-bold text-xs text-white\">普通用户 (User)</span></div><span class=\"text-[10px] bg-slate-900 text-slate-400 border border-slate-800 px-2 py-0.5 rounded-full font-medium\"> 私有隔离沙箱 </span></div><div class=\"space-y-2 text-xs text-slate-300\"><div class=\"flex items-start gap-2\"><span class=\"text-emerald-400 shrink-0 mt-0.5\">✓</span><span class=\"text-[11px]\"><strong>私有订阅聚合与测速</strong>：添加、管理与测试个人独享的机场节点</span></div><div class=\"flex items-start gap-2\"><span class=\"text-emerald-400 shrink-0 mt-0.5\">✓</span><span class=\"text-[11px]\"><strong>个性化分流规则库</strong>：代理/直连/DNS/核心策略与 JS 脚本覆写</span></div><div class=\"flex items-start gap-2\"><span class=\"text-emerald-400 shrink-0 mt-0.5\">✓</span><span class=\"text-[11px]\"><strong>专属订阅转换直链</strong>：Clash / Sing-box / Surge / Shadowrocket 通用直链</span></div><div class=\"flex items-start gap-2\"><span class=\"text-emerald-400 shrink-0 mt-0.5\">✓</span><span class=\"text-[11px]\"><strong>个人多源订阅配额</strong>：拉取时读取上游用量与到期信息，并保存访问日志</span></div><div class=\"flex items-start gap-2 pt-1 border-t border-slate-900 text-slate-500\"><span class=\"text-rose-400 shrink-0 mt-0.5\">✕</span><span class=\"text-[11px] text-slate-400\"><strong>无法访问用户管理</strong>：不可查看、修改或封禁他人账号</span></div><div class=\"flex items-start gap-2 text-slate-500\"><span class=\"text-rose-400 shrink-0 mt-0.5\">✕</span><span class=\"text-[11px] text-slate-400\"><strong>无权修改系统设置</strong>：不可管理其他用户或执行全站快照恢复</span></div></div></div><!-- 超级管理员权限卡片 --><div class=\"bg-slate-950/80 border border-amber-500/20 rounded-xl p-4 space-y-3\"><div class=\"flex items-center justify-between\"><div class=\"flex items-center gap-2\"><span class=\"text-sm\">👑</span><span class=\"font-bold text-xs text-amber-300\">超级管理员 (Admin)</span></div><span class=\"text-[10px] bg-amber-500/10 text-amber-300 border border-amber-500/30 px-2 py-0.5 rounded-full font-semibold\"> 全权系统管控 </span></div><div class=\"space-y-2 text-xs text-slate-300\"><div class=\"flex items-start gap-2\"><span class=\"text-amber-400 shrink-0 mt-0.5\">👑</span><span class=\"text-[11px]\"><strong>完整拥有普通用户全部权限</strong>：可维护管理员个人独立的订阅与规则</span></div><div class=\"flex items-start gap-2\"><span class=\"text-amber-400 shrink-0 mt-0.5\">👑</span><span class=\"text-[11px]\"><strong>用户全生命周期管理</strong>：增删用户、重置密码、修改权限、临时/永久封禁</span></div><div class=\"flex items-start gap-2\"><span class=\"text-amber-400 shrink-0 mt-0.5\">👑</span><span class=\"text-[11px]\"><strong>部署边界清晰</strong>：域名、TLS 证书与 HTTPS 跳转由反向代理统一管理</span></div><div class=\"flex items-start gap-2\"><span class=\"text-amber-400 shrink-0 mt-0.5\">👑</span><span class=\"text-[11px]\"><strong>版本发布中心</strong>：查看 GitHub 版本；升级由服务器安装脚本或容器发布流程执行</span></div><div class=\"flex items-start gap-2\"><span class=\"text-amber-400 shrink-0 mt-0.5\">👑</span><span class=\"text-[11px]\"><strong>全量系统快照</strong>：一键导出账号与配置，用于整站跨机灾备恢复；备份文件包含敏感配置，必须妥善保管</span></div></div></div></div></div>", 1)),
                        _createCommentVNode(" ========================================== "),
                        _createCommentVNode(" 域名与 HTTPS 部署边界 "),
                        _createCommentVNode(" ========================================== "),
                        _cache[332] || (_cache[332] = _createElementVNode("div", { class: "bg-slate-900 border border-slate-800 rounded-2xl p-6 shadow-xl space-y-3" }, [
                          _createElementVNode("h3", { class: "text-base font-bold text-white" }, "域名与 HTTPS"),
                          _createElementVNode("p", { class: "text-xs text-slate-400 leading-relaxed" }, " SubHub 只监听 HTTP。请在 Caddy、Nginx、Traefik 或云代理层绑定域名、签发 TLS 证书并将请求转发到 SubHub 端口；应用不会修改主机网络或证书文件。 ")
                        ], -1 /* CACHED */)),
                        _createCommentVNode(" 系统全局全量快照备份与数据迁移卡片 (Admin System Snapshot Backup & Restore) "),
                        _createElementVNode("div", _hoisted_717, [
                          _createElementVNode("div", _hoisted_718, [
                            _cache[308] || (_cache[308] = _createStaticVNode("<div class=\"flex items-center gap-3\"><div class=\"w-10 h-10 rounded-2xl bg-indigo-500/10 border border-indigo-500/30 flex items-center justify-center text-indigo-400 text-xl font-bold\"> 🔐 </div><div><h3 class=\"text-base font-bold text-white flex items-center gap-2\"><span>系统全局全量备份与跨机迁移</span><span class=\"text-[10px] bg-emerald-500/10 text-emerald-300 border border-emerald-500/30 px-2 py-0.5 rounded-full font-mono font-semibold flex items-center gap-1\"><span>敏感明文备份</span></span></h3><p class=\"text-xs text-slate-400\">一键打包导出整站数据 · 包含账号与私有订阅 · 请仅由管理员安全保管</p></div></div>", 1)),
                            _createCommentVNode(" 操作按钮组 "),
                            _createElementVNode("div", _hoisted_719, [
                              _createCommentVNode(" 导出全量系统快照 "),
                              _createElementVNode("button", {
                                type: "button",
                                onClick: exportSystemSnapshot,
                                disabled: systemBackingUp,
                                class: "px-4 py-2.5 bg-gradient-to-r from-indigo-500 to-blue-600 hover:from-indigo-400 hover:to-blue-500 disabled:opacity-50 text-white text-xs font-semibold rounded-xl shadow-lg shadow-indigo-500/20 transition-all flex items-center gap-1.5 cursor-pointer"
                              }, [
                                _cache[305] || (_cache[305] = _createElementVNode("svg", {
                                  class: "w-4 h-4",
                                  fill: "none",
                                  stroke: "currentColor",
                                  viewBox: "0 0 24 24"
                                }, [
                                  _createElementVNode("path", {
                                    "stroke-linecap": "round",
                                    "stroke-linejoin": "round",
                                    "stroke-width": "2",
                                    d: "M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4"
                                  })
                                ], -1 /* CACHED */)),
                                _createElementVNode("span", null, _toDisplayString(systemBackingUp ? '打包导出中...' : '📤 导出全站系统快照 (JSON)'), 1 /* TEXT */)
                              ], 8 /* PROPS */, _hoisted_720),
                              _createCommentVNode(" 导入全量系统快照 "),
                              _createElementVNode("label", _hoisted_721, [
                                _cache[306] || (_cache[306] = _createElementVNode("svg", {
                                  class: "w-4 h-4",
                                  fill: "none",
                                  stroke: "currentColor",
                                  viewBox: "0 0 24 24"
                                }, [
                                  _createElementVNode("path", {
                                    "stroke-linecap": "round",
                                    "stroke-linejoin": "round",
                                    "stroke-width": "2",
                                    d: "M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12"
                                  })
                                ], -1 /* CACHED */)),
                                _cache[307] || (_cache[307] = _createElementVNode("span", null, "📥 导入系统快照还原", -1 /* CACHED */)),
                                _createElementVNode("input", {
                                  type: "file",
                                  accept: ".json",
                                  onChange: handleSystemSnapshotImport,
                                  class: "hidden"
                                }, null, 40 /* PROPS, NEED_HYDRATION */, _hoisted_722)
                              ])
                            ])
                          ]),
                          _createCommentVNode(" ⚙️ 自动定时备份策略 (仅管理员) "),
                          _createElementVNode("div", _hoisted_723, [
                            _createElementVNode("div", _hoisted_724, [
                              _createElementVNode("div", _hoisted_725, [
                                _cache[311] || (_cache[311] = _createElementVNode("span", { class: "text-lg" }, "⏰", -1 /* CACHED */)),
                                _createElementVNode("div", null, [
                                  _createElementVNode("div", _hoisted_726, [
                                    _cache[309] || (_cache[309] = _createElementVNode("span", null, "自动定时备份策略 (Auto-Backup Scheduler)", -1 /* CACHED */)),
                                    _createElementVNode("span", {
                                      class: _normalizeClass([backupSettings.enable_auto_backup ? 'bg-emerald-500/20 text-emerald-300 border-emerald-500/30' : 'bg-slate-800 text-slate-400 border-slate-700', "px-2 py-0.5 rounded-full text-[10px] font-semibold border"])
                                    }, _toDisplayString(backupSettings.enable_auto_backup ? '● 调度运行中' : '○ 已停用'), 3 /* TEXT, CLASS */)
                                  ]),
                                  _cache[310] || (_cache[310] = _createElementVNode("div", { class: "text-xs text-slate-400" }, "新数据目录首次检查会立即生成本地基线归档，之后按周期创建并裁剪", -1 /* CACHED */))
                                ])
                              ]),
                              _createElementVNode("button", {
                                type: "button",
                                onClick: saveBackupSettingsHandler,
                                disabled: savingBackupSettings,
                                class: "px-3.5 py-1.5 bg-cyan-600 hover:bg-cyan-500 disabled:opacity-50 text-white text-xs font-semibold rounded-xl transition-all flex items-center gap-1.5 cursor-pointer shadow-lg shadow-cyan-500/20"
                              }, [
                                _createElementVNode("span", null, _toDisplayString(savingBackupSettings ? '保存中...' : '💾 保存备份策略'), 1 /* TEXT */)
                              ], 8 /* PROPS */, _hoisted_727)
                            ]),
                            _createElementVNode("div", _hoisted_728, [
                              _createCommentVNode(" 开关 "),
                              _createElementVNode("div", _hoisted_729, [
                                _cache[313] || (_cache[313] = _createElementVNode("div", null, [
                                  _createElementVNode("div", { class: "font-semibold text-white" }, "开启自动定时备份"),
                                  _createElementVNode("div", { class: "text-[11px] text-slate-400" }, "同卷本地归档，不等同于异机灾备")
                                ], -1 /* CACHED */)),
                                _createElementVNode("label", _hoisted_730, [
                                  _withDirectives(_createElementVNode("input", {
                                    type: "checkbox",
                                    "onUpdate:modelValue": $event => ((backupSettings.enable_auto_backup) = $event),
                                    class: "sr-only peer"
                                  }, null, 8 /* PROPS */, _hoisted_731), [
                                    [_vModelCheckbox, backupSettings.enable_auto_backup]
                                  ]),
                                  _cache[312] || (_cache[312] = _createElementVNode("div", { class: "w-9 h-5 bg-slate-800 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-slate-300 after:border after:rounded-full after:h-4 after:w-4 after:transition-all peer-checked:bg-emerald-500" }, null, -1 /* CACHED */))
                                ])
                              ]),
                              _createCommentVNode(" 备份周期 "),
                              _createElementVNode("div", _hoisted_732, [
                                _createElementVNode("div", _hoisted_733, [
                                  _cache[314] || (_cache[314] = _createElementVNode("span", null, "备份周期", -1 /* CACHED */)),
                                  _createElementVNode("span", _hoisted_734, "每 " + _toDisplayString(backupSettings.interval_hours) + " 小时", 1 /* TEXT */)
                                ]),
                                _withDirectives(_createElementVNode("select", {
                                  "onUpdate:modelValue": $event => ((backupSettings.interval_hours) = $event),
                                  class: "w-full px-2.5 py-1.5 bg-slate-950 border border-slate-800 rounded-lg text-xs text-slate-200 focus:outline-none focus:border-cyan-500 font-sans"
                                }, [
                                  _createElementVNode("option", { value: 6 }, "每 6 小时 (高频热备)", 8 /* PROPS */, _hoisted_736),
                                  _createElementVNode("option", { value: 12 }, "每 12 小时 (半天一次)", 8 /* PROPS */, _hoisted_737),
                                  _createElementVNode("option", { value: 24 }, "每 24 小时 (每日定时 · 推荐)", 8 /* PROPS */, _hoisted_738),
                                  _createElementVNode("option", { value: 72 }, "每 3 天 (72 小时)", 8 /* PROPS */, _hoisted_739),
                                  _createElementVNode("option", { value: 168 }, "每周一次 (168 小时)", 8 /* PROPS */, _hoisted_740)
                                ], 8 /* PROPS */, _hoisted_735), [
                                  [
                                    _vModelSelect,
                                    backupSettings.interval_hours,
                                    void 0,
                                    { number: true }
                                  ]
                                ])
                              ]),
                              _createCommentVNode(" 最大保留份数 "),
                              _createElementVNode("div", _hoisted_741, [
                                _createElementVNode("div", _hoisted_742, [
                                  _cache[315] || (_cache[315] = _createElementVNode("span", null, "最大保留份数", -1 /* CACHED */)),
                                  _createElementVNode("span", _hoisted_743, "最多 " + _toDisplayString(backupSettings.max_retention) + " 份", 1 /* TEXT */)
                                ]),
                                _withDirectives(_createElementVNode("select", {
                                  "onUpdate:modelValue": $event => ((backupSettings.max_retention) = $event),
                                  class: "w-full px-2.5 py-1.5 bg-slate-950 border border-slate-800 rounded-lg text-xs text-slate-200 focus:outline-none focus:border-amber-500 font-sans"
                                }, [
                                  _createElementVNode("option", { value: 5 }, "保留最近 5 份", 8 /* PROPS */, _hoisted_745),
                                  _createElementVNode("option", { value: 10 }, "保留最近 10 份 (推荐)", 8 /* PROPS */, _hoisted_746),
                                  _createElementVNode("option", { value: 20 }, "保留最近 20 份", 8 /* PROPS */, _hoisted_747),
                                  _createElementVNode("option", { value: 30 }, "保留最近 30 份", 8 /* PROPS */, _hoisted_748)
                                ], 8 /* PROPS */, _hoisted_744), [
                                  [
                                    _vModelSelect,
                                    backupSettings.max_retention,
                                    void 0,
                                    { number: true }
                                  ]
                                ])
                              ])
                            ]),
                            _cache[318] || (_cache[318] = _createElementVNode("div", { class: "text-[11px] text-amber-300 bg-amber-500/10 border border-amber-500/20 px-3 py-2 rounded-lg" }, " 自动归档与原数据默认位于同一服务器存储卷；主机或磁盘故障时可能一并丢失，请另行配置加密异机备份。 ", -1 /* CACHED */)),
                            _createCommentVNode(" 上次备份状态 "),
                            _createElementVNode("div", _hoisted_749, [
                              _createElementVNode("span", null, [
                                _cache[316] || (_cache[316] = _createTextVNode("🕒 上次备份触发时间：", -1 /* CACHED */)),
                                _createElementVNode("strong", _hoisted_750, _toDisplayString(backupSettings.last_backup_time ? new Date(backupSettings.last_backup_time).toLocaleString() : '暂无历史备份记录'), 1 /* TEXT */)
                              ]),
                              _cache[317] || (_cache[317] = _createElementVNode("span", { class: "text-slate-400" }, [
                                _createTextVNode("存储路径："),
                                _createElementVNode("code", { class: "text-cyan-400" }, "./data/backups/")
                              ], -1 /* CACHED */))
                            ])
                          ]),
                          _createCommentVNode(" 🗄️ 服务器端历史快照归档矩阵 "),
                          _createElementVNode("div", _hoisted_751, [
                            _createElementVNode("div", _hoisted_752, [
                              _createElementVNode("div", _hoisted_753, [
                                _cache[321] || (_cache[321] = _createElementVNode("span", { class: "text-lg" }, "🗄️", -1 /* CACHED */)),
                                _createElementVNode("div", null, [
                                  _createElementVNode("div", _hoisted_754, [
                                    _cache[319] || (_cache[319] = _createElementVNode("span", null, "服务器历史快照归档", -1 /* CACHED */)),
                                    _createElementVNode("span", _hoisted_755, " 共 " + _toDisplayString(serverBackups.length) + " 份快照 ", 1 /* TEXT */),
                                    (selectedBackups.length > 0)
                                      ? (_openBlock(), _createElementBlock("span", _hoisted_756, " 已选 " + _toDisplayString(selectedBackups.length) + " 份 ", 1 /* TEXT */))
                                      : _createCommentVNode("v-if", true)
                                  ]),
                                  _cache[320] || (_cache[320] = _createElementVNode("div", { class: "text-xs text-slate-400" }, "支持一键即时无损还原到任意历史时间点，多选批量删除或一键清空", -1 /* CACHED */))
                                ])
                              ]),
                              _createElementVNode("div", _hoisted_757, [
                                _createCommentVNode(" 全选 / 取消全选 "),
                                (serverBackups.length > 0)
                                  ? (_openBlock(), _createElementBlock("button", {
                                      key: 0,
                                      type: "button",
                                      onClick: toggleSelectAllBackups,
                                      class: "px-2.5 py-1.5 bg-slate-900 hover:bg-slate-800 text-slate-300 text-xs rounded-xl border border-slate-700 transition-all flex items-center gap-1.5 cursor-pointer",
                                      title: selectedBackups.length === serverBackups.length ? '取消全选' : '全选所有快照'
                                    }, [
                                      _createElementVNode("span", null, _toDisplayString(selectedBackups.length === serverBackups.length && serverBackups.length > 0 ? '☑️ 取消全选' : '◻️ 全选'), 1 /* TEXT */)
                                    ], 8 /* PROPS */, _hoisted_758))
                                  : _createCommentVNode("v-if", true),
                                _createCommentVNode(" 批量删除选中项 "),
                                (selectedBackups.length > 0)
                                  ? (_openBlock(), _createElementBlock("button", {
                                      key: 1,
                                      type: "button",
                                      onClick: batchDeleteSelectedBackups,
                                      disabled: batchDeletingBackups,
                                      class: "px-3 py-1.5 bg-rose-500/20 hover:bg-rose-500/30 text-rose-300 border border-rose-500/40 text-xs font-semibold rounded-xl transition-all flex items-center gap-1 cursor-pointer animate-pulse"
                                    }, [
                                      _createElementVNode("span", null, "🗑️ 批量删除 (" + _toDisplayString(selectedBackups.length) + ")", 1 /* TEXT */)
                                    ], 8 /* PROPS */, _hoisted_759))
                                  : _createCommentVNode("v-if", true),
                                _createCommentVNode(" 一键清空所有快照 "),
                                (serverBackups.length > 0)
                                  ? (_openBlock(), _createElementBlock("button", {
                                      key: 2,
                                      type: "button",
                                      onClick: clearAllServerBackups,
                                      disabled: batchDeletingBackups,
                                      class: "px-2.5 py-1.5 bg-rose-500/10 hover:bg-rose-500/20 text-rose-400 border border-rose-500/30 text-xs rounded-xl transition-all flex items-center gap-1 cursor-pointer",
                                      title: "一键物理清空所有服务器快照"
                                    }, [...(_cache[322] || (_cache[322] = [
                                      _createElementVNode("span", null, "💥 清空全部", -1 /* CACHED */)
                                    ]))], 8 /* PROPS */, _hoisted_760))
                                  : _createCommentVNode("v-if", true),
                                _createCommentVNode(" 刷新列表 "),
                                _createElementVNode("button", {
                                  type: "button",
                                  onClick: fetchServerBackups,
                                  disabled: loadingBackups,
                                  class: "px-3 py-1.5 bg-slate-800 hover:bg-slate-700 text-slate-300 hover:text-white text-xs font-semibold rounded-xl transition-all flex items-center gap-1.5 cursor-pointer"
                                }, [
                                  _createElementVNode("span", {
                                    class: _normalizeClass({'animate-spin inline-block': loadingBackups})
                                  }, "🔄", 2 /* CLASS */),
                                  _createElementVNode("span", null, _toDisplayString(loadingBackups ? '刷新中...' : '刷新列表'), 1 /* TEXT */)
                                ], 8 /* PROPS */, _hoisted_761),
                                _createCommentVNode(" 立即生成快照 "),
                                _createElementVNode("button", {
                                  type: "button",
                                  onClick: createServerBackupNow,
                                  disabled: creatingBackup,
                                  class: "px-3.5 py-1.5 bg-gradient-to-r from-emerald-600 to-teal-600 hover:from-emerald-500 hover:to-teal-500 disabled:opacity-50 text-white text-xs font-semibold rounded-xl shadow-lg shadow-emerald-500/20 transition-all flex items-center gap-1.5 cursor-pointer"
                                }, [
                                  _createElementVNode("span", null, _toDisplayString(creatingBackup ? '生成中...' : '⚡ 立即生成快照'), 1 /* TEXT */)
                                ], 8 /* PROPS */, _hoisted_762)
                              ])
                            ]),
                            _createCommentVNode(" 快照列表 "),
                            (loadingBackups && serverBackups.length === 0)
                              ? (_openBlock(), _createElementBlock("div", _hoisted_763, " 正在加载快照矩阵... "))
                              : (serverBackups.length === 0)
                                ? (_openBlock(), _createElementBlock("div", _hoisted_764, " 暂无服务器快照，点击上方「⚡ 立即生成快照」创建第一份归档 "))
                                : (_openBlock(), _createElementBlock("div", _hoisted_765, [
                                    (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(serverBackups, (b) => {
                                      return (_openBlock(), _createElementBlock("div", {
                                        key: b.filename,
                                        class: _normalizeClass([selectedBackups.includes(b.filename) ? 'border-cyan-500/50 bg-cyan-950/20 shadow-md shadow-cyan-500/10' : 'bg-slate-900/80 hover:bg-slate-900 border-slate-800 hover:border-slate-700', "border rounded-xl p-3 sm:p-3.5 flex flex-col sm:flex-row items-stretch sm:items-center justify-between gap-3 transition-all"])
                                      }, [
                                        _createElementVNode("div", _hoisted_766, [
                                          _createCommentVNode(" 多选 Checkbox "),
                                          _withDirectives(_createElementVNode("input", {
                                            type: "checkbox",
                                            value: b.filename,
                                            "onUpdate:modelValue": $event => ((selectedBackups) = $event),
                                            class: "w-4 h-4 accent-cyan-500 rounded cursor-pointer shrink-0"
                                          }, null, 8 /* PROPS */, _hoisted_767), [
                                            [_vModelCheckbox, selectedBackups]
                                          ]),
                                          _createElementVNode("div", {
                                            class: _normalizeClass(["w-8 h-8 rounded-lg flex items-center justify-center text-sm shrink-0", b.trigger_type === 'auto' ? 'bg-emerald-500/10 text-emerald-400' : 'bg-cyan-500/10 text-cyan-400'])
                                          }, _toDisplayString(b.trigger_type === 'auto' ? '⏰' : '⚡'), 3 /* TEXT, CLASS */),
                                          _createElementVNode("div", _hoisted_768, [
                                            _createElementVNode("div", _hoisted_769, [
                                              _createElementVNode("span", _hoisted_770, _toDisplayString(b.filename), 1 /* TEXT */),
                                              _createElementVNode("span", {
                                                class: _normalizeClass([b.trigger_type === 'auto' ? 'bg-emerald-500/20 text-emerald-300 border-emerald-500/30' : 'bg-cyan-500/20 text-cyan-300 border-cyan-500/30', "px-1.5 py-0.2 rounded text-[9px] font-sans border shrink-0"])
                                              }, _toDisplayString(b.trigger_type === 'auto' ? '定时自动' : '手动生成'), 3 /* TEXT, CLASS */)
                                            ]),
                                            _createElementVNode("div", _hoisted_771, [
                                              _createElementVNode("span", null, "🕒 " + _toDisplayString(new Date(b.created_at).toLocaleString()), 1 /* TEXT */),
                                              _createElementVNode("span", null, "💾 " + _toDisplayString(formatFileSize(b.size_bytes)), 1 /* TEXT */),
                                              _createElementVNode("span", null, "👤 " + _toDisplayString(b.users_count) + " 用户", 1 /* TEXT */)
                                            ])
                                          ])
                                        ]),
                                        _createElementVNode("div", _hoisted_772, [
                                          _createElementVNode("button", {
                                            type: "button",
                                            onClick: $event => (downloadServerBackup(b.filename)),
                                            class: "px-2.5 py-1 bg-slate-800 hover:bg-slate-700 text-slate-300 hover:text-white text-xs rounded-lg transition-all flex items-center gap-1 cursor-pointer",
                                            title: "下载到本地"
                                          }, [...(_cache[323] || (_cache[323] = [
                                            _createElementVNode("span", null, "📥 下载", -1 /* CACHED */)
                                          ]))], 8 /* PROPS */, _hoisted_773),
                                          _createElementVNode("button", {
                                            type: "button",
                                            onClick: $event => (restoreServerBackup(b.filename)),
                                            class: "px-2.5 py-1 bg-amber-500/20 hover:bg-amber-500/30 text-amber-300 border border-amber-500/30 text-xs rounded-lg transition-all flex items-center gap-1 cursor-pointer font-semibold",
                                            title: "一键还原至此快照"
                                          }, [...(_cache[324] || (_cache[324] = [
                                            _createElementVNode("span", null, "🔄 还原", -1 /* CACHED */)
                                          ]))], 8 /* PROPS */, _hoisted_774),
                                          _createElementVNode("button", {
                                            type: "button",
                                            onClick: $event => (deleteServerBackup(b.filename)),
                                            class: "px-2 py-1 bg-rose-500/10 hover:bg-rose-500/20 text-rose-400 hover:text-rose-300 text-xs rounded-lg transition-all cursor-pointer",
                                            title: "删除此快照"
                                          }, [...(_cache[325] || (_cache[325] = [
                                            _createElementVNode("span", null, "🗑️", -1 /* CACHED */)
                                          ]))], 8 /* PROPS */, _hoisted_775)
                                        ])
                                      ], 2 /* CLASS */))
                                    }), 128 /* KEYED_FRAGMENT */))
                                  ]))
                          ]),
                          _createCommentVNode(" Backup sensitivity notice "),
                          _cache[329] || (_cache[329] = _createElementVNode("div", { class: "bg-slate-950/90 border border-emerald-500/20 rounded-xl p-3.5 flex items-center gap-3 text-xs" }, [
                            _createElementVNode("span", { class: "text-base shrink-0" }, "🛡️"),
                            _createElementVNode("div", { class: "text-[11px] text-slate-300 leading-relaxed" }, [
                              _createElementVNode("span", { class: "text-emerald-400 font-bold" }, "敏感数据提醒："),
                              _createTextVNode(" 快照包含全站账号、机场订阅地址、节点密钥与私有规则，可用于完整恢复。该文件属于高敏感数据，只允许管理员下载并应保存在受控位置。 ")
                            ])
                          ], -1 /* CACHED */)),
                          _createCommentVNode(" 说明与特性指引 "),
                          _cache[330] || (_cache[330] = _createStaticVNode("<div class=\"grid grid-cols-1 md:grid-cols-3 gap-4 text-xs\"><div class=\"bg-slate-950/80 border border-slate-800/80 rounded-xl p-3.5 space-y-1\"><div class=\"font-bold text-white flex items-center gap-1.5\"><span>👥 全量账号及密码哈希</span></div><div class=\"text-slate-400 text-[11px] leading-relaxed\"> 包含平台所有用户的账号名、bcrypt 密码哈希、用户权限角色与创建时间。 </div></div><div class=\"bg-slate-950/80 border border-slate-800/80 rounded-xl p-3.5 space-y-1\"><div class=\"font-bold text-white flex items-center gap-1.5\"><span>🔐 私有配置完整备份</span></div><div class=\"text-slate-400 text-[11px] leading-relaxed\"> 普通用户订阅源与规则会完整写入快照，以便灾备恢复；下载后请按密钥文件等级保管。 </div></div><div class=\"bg-slate-950/80 border border-slate-800/80 rounded-xl p-3.5 space-y-1\"><div class=\"font-bold text-white flex items-center gap-1.5\"><span>🚀 跨机器无缝迁移</span></div><div class=\"text-slate-400 text-[11px] leading-relaxed\"> 更换 VPS 部署后，可导入同一当前版本生成的快照，用户重新登录后读取已恢复配置。 </div></div></div>", 1)),
                          _createCommentVNode(" 系统版本管理快捷卡片 (仅管理员) "),
                          _createElementVNode("div", _hoisted_776, [
                            _createElementVNode("div", _hoisted_777, [
                              _cache[327] || (_cache[327] = _createElementVNode("div", { class: "w-10 h-10 rounded-xl bg-cyan-500/10 text-cyan-400 flex items-center justify-center text-lg" }, " 🚀 ", -1 /* CACHED */)),
                              _createElementVNode("div", null, [
                                _createElementVNode("div", _hoisted_778, [
                                  _cache[326] || (_cache[326] = _createElementVNode("span", null, "系统版本与部署中心", -1 /* CACHED */)),
                                  _createElementVNode("span", _hoisted_779, " v" + _toDisplayString(versionInfo.currentVersion || '2.0.0'), 1 /* TEXT */)
                                ]),
                                _createElementVNode("div", _hoisted_780, _toDisplayString(versionInfo.isDocker ? 'Docker 容器环境' : 'Rust 原生服务') + " · 可检查 GitHub 版本；升级请在服务器执行安装脚本或更新容器镜像 ", 1 /* TEXT */)
                              ])
                            ]),
                            _createElementVNode("button", {
                              onClick: openVersionModal,
                              class: "px-4 py-2 bg-slate-900 hover:bg-slate-800 text-cyan-300 border border-slate-800 hover:border-cyan-500/40 text-xs font-semibold rounded-xl transition-all flex items-center gap-1.5 cursor-pointer"
                            }, [...(_cache[328] || (_cache[328] = [
                              _createElementVNode("span", null, "检查版本与部署说明", -1 /* CACHED */)
                            ]))], 8 /* PROPS */, _hoisted_781)
                          ])
                        ])
                      ]))
                    : _createCommentVNode("v-if", true)
                ], 512 /* NEED_PATCH */), [
                  [_vShow, activeTab === 'settings' || activeTab === 'users']
                ])
              ]),
              _createCommentVNode(" 底部版权 "),
              _cache[334] || (_cache[334] = _createElementVNode("footer", { class: "border-t border-slate-900 text-center py-4 text-xs text-slate-600" }, " Clash Sub Hub © 2026 - 多订阅聚合、配额状态展示与规则分流 ", -1 /* CACHED */))
            ])
          ], 2112 /* STABLE_FRAGMENT, DEV_ROOT_FRAGMENT */)),
      _createCommentVNode(" 访客一键升级云端同步账号模态框 (Promote Guest to Cloud Modal) "),
      showPromoteModal
        ? (_openBlock(), _createElementBlock("div", _hoisted_782, [
            _createElementVNode("div", _hoisted_783, [
              _createElementVNode("div", _hoisted_784, [
                _cache[335] || (_cache[335] = _createElementVNode("div", { class: "flex items-center gap-3" }, [
                  _createElementVNode("div", { class: "w-10 h-10 rounded-2xl bg-gradient-to-tr from-cyan-500 to-blue-600 flex items-center justify-center text-white text-lg font-bold shadow-lg shadow-cyan-500/25" }, " ☁️ "),
                  _createElementVNode("div", null, [
                    _createElementVNode("h3", { class: "text-base font-bold text-white" }, "升级为云端同步账号"),
                    _createElementVNode("p", { class: "text-[11px] text-slate-400" }, "注册后将当前浏览器配置保存到这台 SubHub 服务器")
                  ])
                ], -1 /* CACHED */)),
                _createElementVNode("button", {
                  onClick: $event => (showPromoteModal = false),
                  class: "text-slate-400 hover:text-white text-xl p-1 leading-none cursor-pointer"
                }, "×", 8 /* PROPS */, _hoisted_785)
              ]),
              _createElementVNode("form", {
                onSubmit: _withModifiers(promoteGuestToCloud, ["prevent"]),
                class: "space-y-3.5 text-xs"
              }, [
                _createElementVNode("div", null, [
                  _cache[336] || (_cache[336] = _createElementVNode("label", { class: "block text-slate-400 font-semibold mb-1" }, "设置用户名", -1 /* CACHED */)),
                  _withDirectives(_createElementVNode("input", {
                    "onUpdate:modelValue": $event => ((promoteForm.username) = $event),
                    type: "text",
                    placeholder: "3-64 位 ASCII 字母、数字或 _-.@",
                    minlength: "3",
                    maxlength: "64",
                    pattern: "[A-Za-z0-9_@.-]+",
                    class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-cyan-500",
                    required: ""
                  }, null, 8 /* PROPS */, _hoisted_787), [
                    [_vModelText, promoteForm.username]
                  ])
                ]),
                _createElementVNode("div", null, [
                  _cache[337] || (_cache[337] = _createElementVNode("label", { class: "block text-slate-400 font-semibold mb-1" }, "设置密码", -1 /* CACHED */)),
                  _withDirectives(_createElementVNode("input", {
                    "onUpdate:modelValue": $event => ((promoteForm.password) = $event),
                    type: "password",
                    placeholder: "至少 12 位字符",
                    maxlength: "72",
                    class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-cyan-500",
                    required: ""
                  }, null, 8 /* PROPS */, _hoisted_788), [
                    [_vModelText, promoteForm.password]
                  ])
                ]),
                _createElementVNode("div", null, [
                  _cache[338] || (_cache[338] = _createElementVNode("label", { class: "block text-slate-400 font-semibold mb-1" }, "确认密码", -1 /* CACHED */)),
                  _withDirectives(_createElementVNode("input", {
                    "onUpdate:modelValue": $event => ((promoteForm.confirmPassword) = $event),
                    type: "password",
                    placeholder: "再次输入密码",
                    maxlength: "72",
                    class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-cyan-500",
                    required: ""
                  }, null, 8 /* PROPS */, _hoisted_789), [
                    [_vModelText, promoteForm.confirmPassword]
                  ])
                ]),
                _createElementVNode("div", _hoisted_790, [
                  _cache[339] || (_cache[339] = _createElementVNode("div", { class: "font-bold flex items-center gap-1" }, [
                    _createElementVNode("span", null, "服务器同步：")
                  ], -1 /* CACHED */)),
                  _createElementVNode("p", _hoisted_791, " 创建账号后，您当前的 " + _toDisplayString((config.subscriptions || []).length) + " 个订阅源与全部规则将保存到服务器并分配专属长 Token，支持手机和客户端自动拉取更新。 ", 1 /* TEXT */)
                ]),
                _createElementVNode("div", _hoisted_792, [
                  (!currentUser.isGuest)
                    ? (_openBlock(), _createElementBlock("button", {
                        key: 0,
                        type: "button",
                        onClick: $event => (showPromoteModal = false),
                        class: "px-4 py-2.5 bg-slate-800 hover:bg-slate-700 text-slate-300 rounded-xl text-xs font-semibold cursor-pointer transition-all"
                      }, " 取消 ", 8 /* PROPS */, _hoisted_793))
                    : _createCommentVNode("v-if", true),
                  _createElementVNode("button", {
                    type: "submit",
                    disabled: loading,
                    class: "px-5 py-2.5 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white rounded-xl text-xs font-semibold shadow-lg shadow-cyan-500/25 cursor-pointer transition-all flex items-center gap-1.5"
                  }, [
                    _createElementVNode("span", null, _toDisplayString(loading ? '同步注册中...' : '立即升级并同步'), 1 /* TEXT */)
                  ], 8 /* PROPS */, _hoisted_794)
                ])
              ], 40 /* PROPS, NEED_HYDRATION */, _hoisted_786)
            ])
          ]))
        : _createCommentVNode("v-if", true),
      _createCommentVNode(" 浏览器本地模式 vs 账号云端模式功能边界对照弹窗 "),
      showBoundaryModal
        ? (_openBlock(), _createElementBlock("div", _hoisted_795, [
            _createElementVNode("div", _hoisted_796, [
              _createElementVNode("div", _hoisted_797, [
                _cache[340] || (_cache[340] = _createStaticVNode("<div class=\"flex items-center gap-3\"><div class=\"w-10 h-10 rounded-2xl bg-gradient-to-tr from-cyan-500/20 to-emerald-500/20 border border-cyan-500/30 flex items-center justify-center text-cyan-400 text-xl font-bold shadow-lg shadow-cyan-500/10\"> ⚖️ </div><div><h3 class=\"text-sm sm:text-base font-bold text-white flex items-center gap-2\"><span>功能边界对照表</span><span class=\"text-[10px] font-mono bg-slate-950 text-cyan-400 px-2 py-0.5 rounded-full border border-slate-800 font-normal\"> Matrix </span></h3><p class=\"text-[10px] sm:text-[11px] text-slate-400\">帮助您根据对“自动同步”与“极致隐私”的需求选择模式</p></div></div>", 1)),
                _createElementVNode("button", {
                  onClick: $event => (showBoundaryModal = false),
                  class: "text-slate-400 hover:text-white text-xl p-1 leading-none cursor-pointer"
                }, "×", 8 /* PROPS */, _hoisted_798)
              ]),
              _cache[341] || (_cache[341] = _createStaticVNode("<div class=\"overflow-y-auto custom-scrollbar flex-1 space-y-4 pr-1\"><table class=\"w-full text-left text-xs border-collapse\"><thead><tr class=\"text-slate-400 border-b border-slate-800 bg-slate-950/80 font-semibold sticky top-0\"><th class=\"py-2.5 px-3 w-1/4\">功能特性维度</th><th class=\"py-2.5 px-3 w-3/8 text-emerald-400 font-bold\">🛡️ 浏览器本地模式</th><th class=\"py-2.5 px-3 w-3/8 text-cyan-400 font-bold\">☁️ 账号云端托管同步模式</th></tr></thead><tbody class=\"divide-y divide-slate-800/60\"><tr class=\"hover:bg-slate-950/40\"><td class=\"py-2.5 px-3 font-semibold text-slate-200\">1. 账户体系</td><td class=\"py-2.5 px-3 text-emerald-300\">免注册即开即用（0 账号生成）</td><td class=\"py-2.5 px-3 text-slate-300\">需注册并使用独立密码登录</td></tr><tr class=\"hover:bg-slate-950/40\"><td class=\"py-2.5 px-3 font-semibold text-slate-200\">2. 数据存储</td><td class=\"py-2.5 px-3 text-emerald-300\">仅本浏览器 LocalStorage</td><td class=\"py-2.5 px-3 text-cyan-300\">VPS 磁盘独立用户 JSON 文件</td></tr><tr class=\"hover:bg-slate-950/40\"><td class=\"py-2.5 px-3 font-semibold text-slate-200\">3. 隐私与留存</td><td class=\"py-2.5 px-3 text-emerald-400 font-bold\">仅浏览器持久化；服务端临时处理</td><td class=\"py-2.5 px-3 text-slate-300\">明文 JSON 与完整快照，管理员可读取</td></tr><tr class=\"hover:bg-slate-950/40\"><td class=\"py-2.5 px-3 font-semibold text-slate-200\">4. 客户端 24h 自动拉取</td><td class=\"py-2.5 px-3 text-rose-400 font-semibold\">❌ 不支持（需手动下载配置导入）</td><td class=\"py-2.5 px-3 text-emerald-400 font-semibold\">✅ 完整支持短直链静默更新</td></tr><tr class=\"hover:bg-slate-950/40\"><td class=\"py-2.5 px-3 font-semibold text-slate-200\">5. 多设备漫游</td><td class=\"py-2.5 px-3 text-amber-400 font-semibold\">⚠️ 当前浏览器独立（需手动导入/导出 JSON）</td><td class=\"py-2.5 px-3 text-emerald-400 font-semibold\">✅ 登录或刷新时读取同一服务器版本</td></tr><tr class=\"hover:bg-slate-950/40\"><td class=\"py-2.5 px-3 font-semibold text-slate-200\">6. 规则/重命名/DNS</td><td class=\"py-2.5 px-3 text-emerald-400 font-semibold\">✅ 完整支持全部 GUI 规则</td><td class=\"py-2.5 px-3 text-emerald-400 font-semibold\">✅ 完整支持全部 GUI 规则</td></tr><tr class=\"hover:bg-slate-950/40\"><td class=\"py-2.5 px-3 font-semibold text-slate-200\">7. 节点 TCP 连通性检测</td><td class=\"py-2.5 px-3 text-emerald-400 font-semibold\">✅ 服务端按请求执行 TCP 连通性检测</td><td class=\"py-2.5 px-3 text-emerald-400 font-semibold\">✅ 服务端按请求执行 TCP 连通性检测</td></tr><tr class=\"hover:bg-slate-950/40\"><td class=\"py-2.5 px-3 font-semibold text-slate-200\">8. 订阅当前用量看板</td><td class=\"py-2.5 px-3 text-slate-400\">仅单次查看（不存历史日志）</td><td class=\"py-2.5 px-3 text-emerald-400 font-semibold\">✅ 当前用量看板与到期管理</td></tr><tr class=\"hover:bg-slate-950/40\"><td class=\"py-2.5 px-3 font-semibold text-slate-200\">9. 模式迁移与升级</td><td class=\"py-2.5 px-3 text-cyan-300\">随时一键升级为云端同步账号</td><td class=\"py-2.5 px-3 text-cyan-300\">可重置当前账号配置；账号与审计记录仍由服务器保留</td></tr></tbody></table></div>", 1)),
              _createElementVNode("div", _hoisted_799, [
                _createElementVNode("button", {
                  type: "button",
                  onClick: $event => (showBoundaryModal = false),
                  class: "px-5 py-2.5 bg-slate-800 hover:bg-slate-700 text-cyan-300 rounded-xl text-xs font-semibold cursor-pointer transition-all"
                }, " 关闭 ", 8 /* PROPS */, _hoisted_800)
              ])
            ])
          ]))
        : _createCommentVNode("v-if", true),
      _createCommentVNode(" 多版本归档管理与更新中心模态框 (Multi-Version Release Hub Modal) "),
      showVersionModal
        ? (_openBlock(), _createElementBlock("div", _hoisted_801, [
            _createElementVNode("div", _hoisted_802, [
              _createCommentVNode(" 弹窗顶部标题 "),
              _createElementVNode("div", _hoisted_803, [
                _cache[342] || (_cache[342] = _createStaticVNode("<div class=\"flex items-center gap-3\"><div class=\"w-9 h-9 sm:w-10 sm:h-10 rounded-2xl bg-gradient-to-tr from-cyan-500 to-blue-600 flex items-center justify-center text-white text-sm sm:text-base font-bold shadow-lg shadow-cyan-500/25 shrink-0\"> 🚀 </div><div><h3 class=\"text-sm sm:text-base font-bold text-white flex items-center gap-2\"><span>SubHub 发布中心</span><span class=\"text-[9px] sm:text-[10px] font-mono bg-cyan-950 text-cyan-400 border border-cyan-500/30 px-1.5 py-0.2 rounded-full\"> Release Hub </span></h3><p class=\"text-[10px] sm:text-[11px] text-slate-400\">历史版本说明 · 在线检查 · 服务器端部署</p></div></div>", 1)),
                _createElementVNode("button", {
                  onClick: $event => (showVersionModal = false),
                  class: "text-slate-400 hover:text-white text-xl p-1 leading-none cursor-pointer"
                }, "×", 8 /* PROPS */, _hoisted_804)
              ]),
              _createCommentVNode(" 本地当前版本状态条与刷新按钮 "),
              _createElementVNode("div", _hoisted_805, [
                _createElementVNode("div", _hoisted_806, [
                  _createElementVNode("div", null, [
                    _cache[343] || (_cache[343] = _createElementVNode("span", { class: "text-[10px] sm:text-[11px] text-slate-500 block" }, "当前版本", -1 /* CACHED */)),
                    _createElementVNode("span", _hoisted_807, " v" + _toDisplayString(versionInfo.currentVersion || '2.0.0'), 1 /* TEXT */)
                  ]),
                  _cache[346] || (_cache[346] = _createElementVNode("div", { class: "h-6 w-px bg-slate-800" }, null, -1 /* CACHED */)),
                  _createElementVNode("div", null, [
                    _cache[344] || (_cache[344] = _createElementVNode("span", { class: "text-[10px] sm:text-[11px] text-slate-500 block" }, "部署模式", -1 /* CACHED */)),
                    _createElementVNode("span", _hoisted_808, _toDisplayString(versionInfo.isDocker ? 'Docker' : 'Rust 原生'), 1 /* TEXT */)
                  ]),
                  _cache[347] || (_cache[347] = _createElementVNode("div", { class: "h-6 w-px bg-slate-800" }, null, -1 /* CACHED */)),
                  _createElementVNode("div", null, [
                    _cache[345] || (_cache[345] = _createElementVNode("span", { class: "text-[10px] sm:text-[11px] text-slate-500 block" }, "Git 提交", -1 /* CACHED */)),
                    _createElementVNode("span", _hoisted_809, _toDisplayString(versionInfo.commitHash ? '#' + versionInfo.commitHash : 'Release'), 1 /* TEXT */)
                  ])
                ]),
                _createElementVNode("button", {
                  onClick: $event => (fetchVersionInfo(false, true)),
                  disabled: checkingVersion,
                  class: "w-full sm:w-auto justify-center px-3 py-1.5 bg-slate-900 hover:bg-slate-800 disabled:opacity-60 text-cyan-300 border border-slate-800 hover:border-cyan-500/40 rounded-xl font-semibold flex items-center gap-1.5 transition-all cursor-pointer text-xs"
                }, [
                  checkingVersion
                    ? (_openBlock(), _createElementBlock("span", _hoisted_811, "⏳"))
                    : (_openBlock(), _createElementBlock("span", _hoisted_812, "⚡")),
                  _createElementVNode("span", null, _toDisplayString(checkingVersion ? '同步中...' : '刷新版本矩阵'), 1 /* TEXT */)
                ], 8 /* PROPS */, _hoisted_810)
              ]),
              _createCommentVNode(" 历史版本矩阵与更新日志时间线列表 "),
              _createElementVNode("div", _hoisted_813, [
                (_openBlock(true), _createElementBlock(_Fragment, null, _renderList((versionInfo.versions || []), (v) => {
                  return (_openBlock(), _createElementBlock("div", {
                    key: v.version,
                    class: _normalizeClass(["bg-slate-950/80 rounded-2xl border p-4 transition-all space-y-2.5", v.isCurrent ? 'border-emerald-500/40 bg-emerald-950/10' : (v.isLatest ? 'border-cyan-500/30' : 'border-slate-800/90')])
                  }, [
                    _createCommentVNode(" 版本卡片头部 "),
                    _createElementVNode("div", _hoisted_814, [
                      _createElementVNode("div", _hoisted_815, [
                        _createElementVNode("div", _hoisted_816, [
                          _createElementVNode("span", _hoisted_817, "v" + _toDisplayString(v.version), 1 /* TEXT */),
                          (v.isCurrent)
                            ? (_openBlock(), _createElementBlock("span", _hoisted_818, " 🟢 当前运行版本 "))
                            : (v.isLatest)
                              ? (_openBlock(), _createElementBlock("span", _hoisted_819, [...(_cache[348] || (_cache[348] = [
                                  _createElementVNode("span", { class: "w-1.5 h-1.5 rounded-full bg-cyan-400 animate-ping" }, null, -1 /* CACHED */),
                                  _createElementVNode("span", null, "🚀 官方最新版", -1 /* CACHED */)
                                ]))]))
                              : (_openBlock(), _createElementBlock("span", _hoisted_820, " 📦 历史归档版 ")),
                          _createElementVNode("span", _hoisted_821, _toDisplayString(v.publishedAt ? formatDate(v.publishedAt) : ''), 1 /* TEXT */)
                        ]),
                        _createElementVNode("div", _hoisted_822, _toDisplayString(v.name), 1 /* TEXT */)
                      ]),
                      _createCommentVNode(" 操作按钮 "),
                      _createElementVNode("div", _hoisted_823, [
                        (v.isCurrent)
                          ? (_openBlock(), _createElementBlock("button", _hoisted_824, [...(_cache[349] || (_cache[349] = [
                              _createElementVNode("span", null, "🟢 当前运行中", -1 /* CACHED */)
                            ]))]))
                          : (v.actionType === 'upgrade')
                            ? (_openBlock(), _createElementBlock("button", _hoisted_825, [...(_cache[350] || (_cache[350] = [
                                _createElementVNode("span", null, "服务器端升级", -1 /* CACHED */)
                              ]))]))
                            : _createCommentVNode("v-if", true)
                      ])
                    ]),
                    _createCommentVNode(" 特性亮点标签 (Highlights) "),
                    (getVersionHighlights(v) && getVersionHighlights(v).length)
                      ? (_openBlock(), _createElementBlock("div", _hoisted_826, [
                          (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(getVersionHighlights(v), (h, hIdx) => {
                            return (_openBlock(), _createElementBlock("span", {
                              key: hIdx,
                              class: "px-2 py-0.5 rounded-md bg-slate-900/90 text-slate-300 border border-slate-800 text-[10px] font-sans"
                            }, _toDisplayString(h), 1 /* TEXT */))
                          }), 128 /* KEYED_FRAGMENT */))
                        ]))
                      : _createCommentVNode("v-if", true),
                    _createCommentVNode(" 详细中文更新日志展开 "),
                    _createElementVNode("div", _hoisted_827, [
                      _createElementVNode("button", {
                        type: "button",
                        onClick: $event => (toggleVersionDetails(v.version)),
                        class: "text-[11px] text-cyan-400 hover:text-cyan-300 flex items-center gap-1 font-medium cursor-pointer transition-colors"
                      }, [
                        _createElementVNode("span", null, _toDisplayString(expandedVersions[v.version] ? '🔼 收起详细说明' : '🔽 查看完整中文更新介绍'), 1 /* TEXT */)
                      ], 8 /* PROPS */, _hoisted_828),
                      _withDirectives(_createElementVNode("div", {
                        class: "mt-2 p-3 bg-black/70 rounded-xl border border-slate-800/80 text-xs text-slate-300 font-sans leading-relaxed whitespace-pre-wrap select-text",
                        innerHTML: renderChangelogHtml(v.changelogZh)
                      }, null, 8 /* PROPS */, _hoisted_829), [
                        [_vShow, expandedVersions[v.version]]
                      ])
                    ])
                  ], 2 /* CLASS */))
                }), 128 /* KEYED_FRAGMENT */))
              ]),
              _createCommentVNode(" 底部快捷操作与 GitHub 入口 "),
              _createElementVNode("div", _hoisted_830, [
                _createElementVNode("a", {
                  href: versionInfo.repoUrl || 'https://github.com/wm1634208243/sub-hub',
                  target: "_blank",
                  class: "py-2 px-1 bg-slate-950 hover:bg-slate-800 border border-slate-800 rounded-xl text-slate-300 hover:text-white transition-colors block text-[11px]"
                }, " ⭐️ Star 项目 ", 8 /* PROPS */, _hoisted_831),
                _createElementVNode("a", {
                  href: (versionInfo.repoUrl || 'https://github.com/wm1634208243/sub-hub') + '/issues',
                  target: "_blank",
                  class: "py-2 px-1 bg-slate-950 hover:bg-slate-800 border border-slate-800 rounded-xl text-slate-300 hover:text-amber-300 transition-colors block text-[11px]"
                }, " 🐛 反馈 Issue ", 8 /* PROPS */, _hoisted_832),
                _createElementVNode("a", {
                  href: (versionInfo.repoUrl || 'https://github.com/wm1634208243/sub-hub') + '/releases',
                  target: "_blank",
                  class: "py-2 px-1 bg-slate-950 hover:bg-slate-800 border border-slate-800 rounded-xl text-slate-300 hover:text-emerald-300 transition-colors block text-[11px]"
                }, " 📜 GitHub Releases ", 8 /* PROPS */, _hoisted_833)
              ])
            ])
          ]))
        : _createCommentVNode("v-if", true),
      _createCommentVNode(" 禁用/封禁用户时长设置模态框 (Ban User Modal) "),
      showBanModal
        ? (_openBlock(), _createElementBlock("div", _hoisted_834, [
            _createElementVNode("div", _hoisted_835, [
              _createCommentVNode(" 弹窗标题 "),
              _createElementVNode("div", _hoisted_836, [
                _createElementVNode("div", _hoisted_837, [
                  _cache[352] || (_cache[352] = _createElementVNode("div", { class: "w-9 h-9 rounded-2xl bg-rose-500/10 border border-rose-500/20 text-rose-400 flex items-center justify-center text-base font-bold" }, " 🚫 ", -1 /* CACHED */)),
                  _createElementVNode("div", null, [
                    _createElementVNode("h3", _hoisted_838, "禁用用户【" + _toDisplayString(banTargetUser?.username) + "】", 1 /* TEXT */),
                    _cache[351] || (_cache[351] = _createElementVNode("p", { class: "text-[11px] text-slate-400" }, "设置封禁时长与原因 · 到期全自动解禁", -1 /* CACHED */))
                  ])
                ]),
                _createElementVNode("button", {
                  onClick: $event => (showBanModal = false),
                  class: "text-slate-400 hover:text-white text-xl p-1 leading-none cursor-pointer"
                }, "×", 8 /* PROPS */, _hoisted_839)
              ]),
              _createElementVNode("form", {
                onSubmit: _withModifiers(confirmBanUser, ["prevent"]),
                class: "space-y-4"
              }, [
                _createCommentVNode(" 禁用时长选择 "),
                _createElementVNode("div", _hoisted_841, [
                  _cache[353] || (_cache[353] = _createElementVNode("label", { class: "text-xs text-slate-300 font-semibold flex items-center justify-between" }, [
                    _createElementVNode("span", null, "⏱️ 禁用封禁时长"),
                    _createElementVNode("span", { class: "text-[10px] text-cyan-400 font-normal" }, "到期系统自动恢复正常")
                  ], -1 /* CACHED */)),
                  _createElementVNode("div", _hoisted_842, [
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (banDurationType = '10m'),
                      class: _normalizeClass([banDurationType === '10m' ? 'bg-cyan-500/20 text-cyan-300 border-cyan-500/50 font-bold' : 'bg-slate-950 text-slate-400 border-slate-800 hover:border-slate-700', "py-2 px-2 rounded-xl border text-xs text-center transition-all cursor-pointer"])
                    }, " ⚡ 10 分钟 ", 10 /* CLASS, PROPS */, _hoisted_843),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (banDurationType = '1h'),
                      class: _normalizeClass([banDurationType === '1h' ? 'bg-cyan-500/20 text-cyan-300 border-cyan-500/50 font-bold' : 'bg-slate-950 text-slate-400 border-slate-800 hover:border-slate-700', "py-2 px-2 rounded-xl border text-xs text-center transition-all cursor-pointer"])
                    }, " ⏱️ 1 小时 ", 10 /* CLASS, PROPS */, _hoisted_844),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (banDurationType = '24h'),
                      class: _normalizeClass([banDurationType === '24h' ? 'bg-cyan-500/20 text-cyan-300 border-cyan-500/50 font-bold' : 'bg-slate-950 text-slate-400 border-slate-800 hover:border-slate-700', "py-2 px-2 rounded-xl border text-xs text-center transition-all cursor-pointer"])
                    }, " 📅 24 小时 (1天) ", 10 /* CLASS, PROPS */, _hoisted_845),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (banDurationType = '7d'),
                      class: _normalizeClass([banDurationType === '7d' ? 'bg-cyan-500/20 text-cyan-300 border-cyan-500/50 font-bold' : 'bg-slate-950 text-slate-400 border-slate-800 hover:border-slate-700', "py-2 px-2 rounded-xl border text-xs text-center transition-all cursor-pointer"])
                    }, " 📆 7 天 ", 10 /* CLASS, PROPS */, _hoisted_846),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (banDurationType = '30d'),
                      class: _normalizeClass([banDurationType === '30d' ? 'bg-cyan-500/20 text-cyan-300 border-cyan-500/50 font-bold' : 'bg-slate-950 text-slate-400 border-slate-800 hover:border-slate-700', "py-2 px-2 rounded-xl border text-xs text-center transition-all cursor-pointer"])
                    }, " 🗓️ 30 天 ", 10 /* CLASS, PROPS */, _hoisted_847),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (banDurationType = 'permanent'),
                      class: _normalizeClass([banDurationType === 'permanent' ? 'bg-rose-500/20 text-rose-300 border-rose-500/50 font-bold' : 'bg-slate-950 text-slate-400 border-slate-800 hover:border-slate-700', "py-2 px-2 rounded-xl border text-xs text-center transition-all cursor-pointer"])
                    }, " ♾️ 永久禁用 ", 10 /* CLASS, PROPS */, _hoisted_848),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (banDurationType = 'custom'),
                      class: _normalizeClass([banDurationType === 'custom' ? 'bg-cyan-500/20 text-cyan-300 border-cyan-500/50 font-bold' : 'bg-slate-950 text-slate-400 border-slate-800 hover:border-slate-700', "py-2 px-2 rounded-xl border text-xs text-center transition-all cursor-pointer col-span-3"])
                    }, " 🕒 自定义解禁时间 (指定具体日期与时间) ", 10 /* CLASS, PROPS */, _hoisted_849)
                  ]),
                  _createCommentVNode(" 自定义时间输入框 "),
                  (banDurationType === 'custom')
                    ? (_openBlock(), _createElementBlock("div", _hoisted_850, [
                        _withDirectives(_createElementVNode("input", {
                          type: "datetime-local",
                          "onUpdate:modelValue": $event => ((banCustomUntil) = $event),
                          class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3 py-2 text-xs text-white focus:outline-none focus:border-cyan-500 font-mono",
                          required: ""
                        }, null, 8 /* PROPS */, _hoisted_851), [
                          [_vModelText, banCustomUntil]
                        ])
                      ]))
                    : _createCommentVNode("v-if", true)
                ]),
                _createCommentVNode(" 禁用原因 (选填) "),
                _createElementVNode("div", _hoisted_852, [
                  _cache[354] || (_cache[354] = _createElementVNode("label", { class: "text-xs text-slate-400 block font-semibold" }, "封禁原因说明 (选填)", -1 /* CACHED */)),
                  _withDirectives(_createElementVNode("input", {
                    type: "text",
                    "onUpdate:modelValue": $event => ((banReason) = $event),
                    placeholder: "例如：临时封禁测试 / 滥用流量 / 异常请求",
                    class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3.5 py-2 text-xs text-white focus:outline-none focus:border-cyan-500"
                  }, null, 8 /* PROPS */, _hoisted_853), [
                    [_vModelText, banReason]
                  ])
                ]),
                _createCommentVNode(" 解禁预览与风险提示卡片 "),
                _createElementVNode("div", _hoisted_854, [
                  _createElementVNode("div", _hoisted_855, [
                    _cache[355] || (_cache[355] = _createElementVNode("span", { class: "flex items-center gap-1" }, "⏰ 预计解禁时间:", -1 /* CACHED */)),
                    _createElementVNode("span", _hoisted_856, _toDisplayString(calculatedBanUntilPreview), 1 /* TEXT */)
                  ]),
                  _createElementVNode("div", _hoisted_857, [
                    _cache[357] || (_cache[357] = _createElementVNode("p", null, [
                      _createTextVNode("• 该用户当前所有活跃登录会话将被"),
                      _createElementVNode("strong", null, "立即强制下线")
                    ], -1 /* CACHED */)),
                    _cache[358] || (_cache[358] = _createElementVNode("p", null, [
                      _createTextVNode("• 该用户的全部客户端订阅及规则直链将"),
                      _createElementVNode("strong", null, "立即返回 403 暂停分流")
                    ], -1 /* CACHED */)),
                    (banDurationType !== 'permanent')
                      ? (_openBlock(), _createElementBlock("p", _hoisted_858, [...(_cache[356] || (_cache[356] = [
                          _createTextVNode("• 到期后，服务端", -1 /* CACHED */),
                          _createElementVNode("strong", null, "自动解除封禁", -1 /* CACHED */),
                          _createTextVNode("，用户无需管理员干预即可重新登录并恢复订阅", -1 /* CACHED */)
                        ]))]))
                      : (_openBlock(), _createElementBlock("p", _hoisted_859, "• 永久禁用模式下，需管理员手动点击「解禁启用」恢复"))
                  ])
                ]),
                _createCommentVNode(" 底部操作按钮 "),
                _createElementVNode("div", _hoisted_860, [
                  _createElementVNode("button", {
                    type: "button",
                    onClick: $event => (showBanModal = false),
                    class: "px-4 py-2 bg-slate-800 hover:bg-slate-700 text-slate-300 rounded-xl text-xs transition-colors cursor-pointer"
                  }, " 取消 ", 8 /* PROPS */, _hoisted_861),
                  _cache[359] || (_cache[359] = _createElementVNode("button", {
                    type: "submit",
                    class: "px-4 py-2 bg-gradient-to-r from-rose-600 to-red-600 hover:from-rose-500 hover:to-red-500 text-white rounded-xl text-xs font-semibold shadow-lg shadow-rose-600/25 transition-all cursor-pointer flex items-center gap-1"
                  }, [
                    _createElementVNode("span", null, "🚫 确认执行禁用")
                  ], -1 /* CACHED */))
                ])
              ], 40 /* PROPS, NEED_HYDRATION */, _hoisted_840)
            ])
          ]))
        : _createCommentVNode("v-if", true),
      _createCommentVNode(" 管理员重置用户密码模态框 (Admin Reset User Password Modal) "),
      showAdminResetPwdModal
        ? (_openBlock(), _createElementBlock("div", _hoisted_862, [
            _createElementVNode("div", _hoisted_863, [
              _createCommentVNode(" 弹窗标题 "),
              _createElementVNode("div", _hoisted_864, [
                _createElementVNode("div", _hoisted_865, [
                  _cache[361] || (_cache[361] = _createElementVNode("div", { class: "w-9 h-9 rounded-2xl bg-amber-500/10 border border-amber-500/20 text-amber-400 flex items-center justify-center text-base font-bold" }, " 🔑 ", -1 /* CACHED */)),
                  _createElementVNode("div", null, [
                    _createElementVNode("h3", _hoisted_866, "重置用户【" + _toDisplayString(resetTargetUsername) + "】密码", 1 /* TEXT */),
                    _cache[360] || (_cache[360] = _createElementVNode("p", { class: "text-[11px] text-slate-400" }, "为该用户设置新密码 · 提交后立即生效", -1 /* CACHED */))
                  ])
                ]),
                _createElementVNode("button", {
                  onClick: $event => (showAdminResetPwdModal = false),
                  class: "text-slate-400 hover:text-white text-xl p-1 leading-none cursor-pointer"
                }, "×", 8 /* PROPS */, _hoisted_867)
              ]),
              _createElementVNode("form", {
                onSubmit: _withModifiers(submitAdminResetPassword, ["prevent"]),
                class: "space-y-4"
              }, [
                _createCommentVNode(" 快速随机生成密码按钮 "),
                _createElementVNode("div", _hoisted_869, [
                  _cache[363] || (_cache[363] = _createElementVNode("div", { class: "text-xs text-slate-400" }, "需要高安全强度的密码？", -1 /* CACHED */)),
                  _createElementVNode("button", {
                    type: "button",
                    onClick: generateRandomPasswordForReset,
                    class: "text-xs text-amber-400 hover:text-amber-300 font-semibold flex items-center gap-1 bg-amber-500/10 hover:bg-amber-500/20 border border-amber-500/20 px-2.5 py-1 rounded-xl transition-all cursor-pointer"
                  }, [...(_cache[362] || (_cache[362] = [
                    _createElementVNode("span", null, "🎲 随机生成 12 位密码", -1 /* CACHED */)
                  ]))], 8 /* PROPS */, _hoisted_870)
                ]),
                _createCommentVNode(" 新密码输入框 "),
                _createElementVNode("div", null, [
                  _cache[364] || (_cache[364] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1 font-semibold" }, "新密码 (至少 12 位) *", -1 /* CACHED */)),
                  _createElementVNode("div", _hoisted_871, [
                    _withDirectives(_createElementVNode("input", {
                      "onUpdate:modelValue": $event => ((resetPwdForm.password) = $event),
                      type: showResetPassword ? 'text' : 'password',
                      placeholder: "输入新密码",
                      maxlength: "72",
                      class: "w-full bg-slate-950 border border-slate-800 rounded-xl pl-3.5 pr-10 py-2.5 text-xs text-white focus:outline-none focus:border-amber-500 font-mono",
                      required: ""
                    }, null, 8 /* PROPS */, _hoisted_872), [
                      [_vModelDynamic, resetPwdForm.password]
                    ]),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (showResetPassword = !showResetPassword),
                      class: "absolute right-2.5 top-1/2 -translate-y-1/2 text-slate-400 hover:text-white text-xs cursor-pointer p-1",
                      tabindex: "-1"
                    }, _toDisplayString(showResetPassword ? '🙈' : '👁️'), 9 /* TEXT, PROPS */, _hoisted_873)
                  ])
                ]),
                _createCommentVNode(" 确认新密码输入框 "),
                _createElementVNode("div", null, [
                  _cache[365] || (_cache[365] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1 font-semibold" }, "确认新密码 *", -1 /* CACHED */)),
                  _createElementVNode("div", _hoisted_874, [
                    _withDirectives(_createElementVNode("input", {
                      "onUpdate:modelValue": $event => ((resetPwdForm.confirmPassword) = $event),
                      type: showResetConfirmPassword ? 'text' : 'password',
                      placeholder: "再次输入新密码",
                      maxlength: "72",
                      class: "w-full bg-slate-950 border border-slate-800 rounded-xl pl-3.5 pr-10 py-2.5 text-xs text-white focus:outline-none focus:border-amber-500 font-mono",
                      required: ""
                    }, null, 8 /* PROPS */, _hoisted_875), [
                      [_vModelDynamic, resetPwdForm.confirmPassword]
                    ]),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (showResetConfirmPassword = !showResetConfirmPassword),
                      class: "absolute right-2.5 top-1/2 -translate-y-1/2 text-slate-400 hover:text-white text-xs cursor-pointer p-1",
                      tabindex: "-1"
                    }, _toDisplayString(showResetConfirmPassword ? '🙈' : '👁️'), 9 /* TEXT, PROPS */, _hoisted_876)
                  ])
                ]),
                _createCommentVNode(" 底部操作按钮 "),
                _createElementVNode("div", _hoisted_877, [
                  _createElementVNode("button", {
                    type: "button",
                    onClick: $event => (showAdminResetPwdModal = false),
                    class: "px-4 py-2 bg-slate-800 hover:bg-slate-700 text-slate-300 rounded-xl text-xs transition-colors cursor-pointer"
                  }, " 取消 ", 8 /* PROPS */, _hoisted_878),
                  _createElementVNode("button", {
                    type: "submit",
                    disabled: submittingResetPwd,
                    class: "px-4 py-2 bg-gradient-to-r from-amber-500 to-amber-600 hover:from-amber-400 hover:to-amber-500 text-slate-950 rounded-xl text-xs font-bold shadow-lg shadow-amber-500/25 transition-all cursor-pointer flex items-center gap-1.5"
                  }, [
                    submittingResetPwd
                      ? (_openBlock(), _createElementBlock("svg", _hoisted_880, [...(_cache[366] || (_cache[366] = [
                          _createElementVNode("circle", {
                            class: "opacity-25",
                            cx: "12",
                            cy: "12",
                            r: "10",
                            stroke: "currentColor",
                            "stroke-width": "4"
                          }, null, -1 /* CACHED */),
                          _createElementVNode("path", {
                            class: "opacity-75",
                            fill: "currentColor",
                            d: "M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                          }, null, -1 /* CACHED */)
                        ]))]))
                      : _createCommentVNode("v-if", true),
                    _createElementVNode("span", null, _toDisplayString(submittingResetPwd ? '正在重置...' : '🔑 确认重置密码'), 1 /* TEXT */)
                  ], 8 /* PROPS */, _hoisted_879)
                ])
              ], 40 /* PROPS, NEED_HYDRATION */, _hoisted_868)
            ])
          ]))
        : _createCommentVNode("v-if", true),
      _createCommentVNode(" 修改自身密码模态框 (Modal) "),
      showPwdModal
        ? (_openBlock(), _createElementBlock("div", _hoisted_881, [
            _createElementVNode("div", _hoisted_882, [
              _createElementVNode("div", _hoisted_883, [
                _createElementVNode("h3", _hoisted_884, [
                  _createElementVNode("span", null, "🔐 修改【" + _toDisplayString(currentUser.username) + "】登录密码", 1 /* TEXT */)
                ]),
                _createElementVNode("button", {
                  onClick: $event => (showPwdModal = false),
                  class: "text-slate-400 hover:text-white text-xl p-1 leading-none"
                }, "×", 8 /* PROPS */, _hoisted_885)
              ]),
              _createElementVNode("form", {
                onSubmit: _withModifiers(submitChangePassword, ["prevent"]),
                class: "space-y-3.5"
              }, [
                _createElementVNode("div", null, [
                  _cache[369] || (_cache[369] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1 font-semibold" }, "当前原密码 *", -1 /* CACHED */)),
                  _createElementVNode("div", _hoisted_887, [
                    _withDirectives(_createElementVNode("input", {
                      "onUpdate:modelValue": $event => ((pwdForm.oldPassword) = $event),
                      type: showOldPassword ? 'text' : 'password',
                      placeholder: "输入当前旧密码",
                      maxlength: "72",
                      class: "w-full bg-slate-950 border border-slate-800 rounded-xl pl-3.5 pr-10 py-2.5 text-xs text-white focus:outline-none focus:border-cyan-500 font-mono",
                      required: ""
                    }, null, 8 /* PROPS */, _hoisted_888), [
                      [_vModelDynamic, pwdForm.oldPassword]
                    ]),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (showOldPassword = !showOldPassword),
                      class: "absolute right-2.5 top-1/2 -translate-y-1/2 text-slate-500 hover:text-slate-200 transition-colors p-1 cursor-pointer",
                      title: showOldPassword ? '隐藏密码' : '显示密码'
                    }, [
                      (!showOldPassword)
                        ? (_openBlock(), _createElementBlock("svg", _hoisted_890, [...(_cache[367] || (_cache[367] = [
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                            }, null, -1 /* CACHED */),
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"
                            }, null, -1 /* CACHED */)
                          ]))]))
                        : (_openBlock(), _createElementBlock("svg", _hoisted_891, [...(_cache[368] || (_cache[368] = [
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M13.875 18.825A10.05 10.05 0 0112 19c-4.478 0-8.268-2.943-9.543-7a9.97 9.97 0 011.563-3.029m5.858.908a3 3 0 114.243 4.243M9.878 9.878l4.242 4.242M9.88 9.88l-3.29-3.29m7.532 7.532l3.29 3.29M3 3l18 18"
                            }, null, -1 /* CACHED */)
                          ]))]))
                    ], 8 /* PROPS */, _hoisted_889)
                  ])
                ]),
                _createElementVNode("div", null, [
                  _cache[372] || (_cache[372] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1 font-semibold" }, "新密码 (至少 12 位) *", -1 /* CACHED */)),
                  _createElementVNode("div", _hoisted_892, [
                    _withDirectives(_createElementVNode("input", {
                      "onUpdate:modelValue": $event => ((pwdForm.newPassword) = $event),
                      type: showNewPassword ? 'text' : 'password',
                      placeholder: "输入新密码",
                      maxlength: "72",
                      class: "w-full bg-slate-950 border border-slate-800 rounded-xl pl-3.5 pr-10 py-2.5 text-xs text-white focus:outline-none focus:border-cyan-500 font-mono",
                      required: ""
                    }, null, 8 /* PROPS */, _hoisted_893), [
                      [_vModelDynamic, pwdForm.newPassword]
                    ]),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (showNewPassword = !showNewPassword),
                      class: "absolute right-2.5 top-1/2 -translate-y-1/2 text-slate-500 hover:text-slate-200 transition-colors p-1 cursor-pointer",
                      title: showNewPassword ? '隐藏密码' : '显示密码'
                    }, [
                      (!showNewPassword)
                        ? (_openBlock(), _createElementBlock("svg", _hoisted_895, [...(_cache[370] || (_cache[370] = [
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                            }, null, -1 /* CACHED */),
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"
                            }, null, -1 /* CACHED */)
                          ]))]))
                        : (_openBlock(), _createElementBlock("svg", _hoisted_896, [...(_cache[371] || (_cache[371] = [
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M13.875 18.825A10.05 10.05 0 0112 19c-4.478 0-8.268-2.943-9.543-7a9.97 9.97 0 011.563-3.029m5.858.908a3 3 0 114.243 4.243M9.878 9.878l4.242 4.242M9.88 9.88l-3.29-3.29m7.532 7.532l3.29 3.29M3 3l18 18"
                            }, null, -1 /* CACHED */)
                          ]))]))
                    ], 8 /* PROPS */, _hoisted_894)
                  ])
                ]),
                _createElementVNode("div", null, [
                  _cache[375] || (_cache[375] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1 font-semibold" }, "确认新密码 *", -1 /* CACHED */)),
                  _createElementVNode("div", _hoisted_897, [
                    _withDirectives(_createElementVNode("input", {
                      "onUpdate:modelValue": $event => ((pwdForm.confirmPassword) = $event),
                      type: showConfirmPassword ? 'text' : 'password',
                      placeholder: "请再次输入新密码以确认",
                      maxlength: "72",
                      class: "w-full bg-slate-950 border border-slate-800 rounded-xl pl-3.5 pr-10 py-2.5 text-xs text-white focus:outline-none focus:border-cyan-500 font-mono",
                      required: ""
                    }, null, 8 /* PROPS */, _hoisted_898), [
                      [_vModelDynamic, pwdForm.confirmPassword]
                    ]),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (showConfirmPassword = !showConfirmPassword),
                      class: "absolute right-2.5 top-1/2 -translate-y-1/2 text-slate-500 hover:text-slate-200 transition-colors p-1 cursor-pointer",
                      title: showConfirmPassword ? '隐藏密码' : '显示密码'
                    }, [
                      (!showConfirmPassword)
                        ? (_openBlock(), _createElementBlock("svg", _hoisted_900, [...(_cache[373] || (_cache[373] = [
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                            }, null, -1 /* CACHED */),
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"
                            }, null, -1 /* CACHED */)
                          ]))]))
                        : (_openBlock(), _createElementBlock("svg", _hoisted_901, [...(_cache[374] || (_cache[374] = [
                            _createElementVNode("path", {
                              "stroke-linecap": "round",
                              "stroke-linejoin": "round",
                              "stroke-width": "2",
                              d: "M13.875 18.825A10.05 10.05 0 0112 19c-4.478 0-8.268-2.943-9.543-7a9.97 9.97 0 011.563-3.029m5.858.908a3 3 0 114.243 4.243M9.878 9.878l4.242 4.242M9.88 9.88l-3.29-3.29m7.532 7.532l3.29 3.29M3 3l18 18"
                            }, null, -1 /* CACHED */)
                          ]))]))
                    ], 8 /* PROPS */, _hoisted_899)
                  ])
                ]),
                _createElementVNode("div", _hoisted_902, [
                  _createElementVNode("button", {
                    type: "button",
                    onClick: $event => (showPwdModal = false),
                    class: "px-4 py-2 bg-slate-800 hover:bg-slate-700 text-slate-300 text-xs rounded-xl font-medium transition-colors cursor-pointer"
                  }, " 取消 ", 8 /* PROPS */, _hoisted_903),
                  _cache[376] || (_cache[376] = _createElementVNode("button", {
                    type: "submit",
                    class: "px-5 py-2 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white text-xs font-semibold rounded-xl shadow-lg shadow-cyan-500/20 transition-all cursor-pointer"
                  }, " 确认修改密码 ", -1 /* CACHED */))
                ])
              ], 40 /* PROPS, NEED_HYDRATION */, _hoisted_886)
            ])
          ]))
        : _createCommentVNode("v-if", true),
      _createCommentVNode(" 添加/编辑 订阅源模态框 (Modal) "),
      showSubModal
        ? (_openBlock(), _createElementBlock("div", _hoisted_904, [
            _createElementVNode("div", _hoisted_905, [
              _createElementVNode("div", _hoisted_906, [
                _createElementVNode("h3", _hoisted_907, [
                  _createElementVNode("span", null, _toDisplayString(subForm.id ? '✏️ 编辑订阅源' : '➕ 添加上游订阅源'), 1 /* TEXT */)
                ]),
                _createElementVNode("button", {
                  onClick: $event => (showSubModal = false),
                  class: "text-slate-400 hover:text-white text-xl p-1 leading-none cursor-pointer"
                }, "×", 8 /* PROPS */, _hoisted_908)
              ]),
              _createElementVNode("form", {
                onSubmit: _withModifiers(saveSubForm, ["prevent"]),
                class: "flex-1 flex flex-col min-h-0 overflow-hidden mt-3"
              }, [
                _createElementVNode("div", _hoisted_910, [
                  _createElementVNode("div", null, [
                    _cache[377] || (_cache[377] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1 font-semibold" }, "订阅名称 *", -1 /* CACHED */)),
                    _withDirectives(_createElementVNode("input", {
                      "onUpdate:modelValue": $event => ((subForm.name) = $event),
                      type: "text",
                      placeholder: "如 个人主力 VPS / 某商业机场",
                      class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3.5 py-2.5 text-xs text-white focus:outline-none focus:border-cyan-500",
                      required: ""
                    }, null, 8 /* PROPS */, _hoisted_911), [
                      [_vModelText, subForm.name]
                    ])
                  ]),
                  _createElementVNode("div", null, [
                    _cache[378] || (_cache[378] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1 font-semibold" }, "订阅 URL 地址 / 单节点或多节点链接 *", -1 /* CACHED */)),
                    _withDirectives(_createElementVNode("input", {
                      "onUpdate:modelValue": $event => ((subForm.url) = $event),
                      type: "text",
                      placeholder: "https://... 订阅链接 或 vless://, vmess://, trojan://, ss://, hy2:// 单节点/多节点链接",
                      class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3.5 py-2.5 text-xs text-cyan-300 font-mono focus:outline-none focus:border-cyan-500",
                      required: ""
                    }, null, 8 /* PROPS */, _hoisted_912), [
                      [_vModelText, subForm.url]
                    ]),
                    _cache[379] || (_cache[379] = _createStaticVNode("<p class=\"text-[11px] text-slate-500 mt-1\">支持各类商业机场、X-UI / 3X-UI、Clash YAML、Base64，以及直接粘贴 <code class=\"text-cyan-400\">vless://</code>、<code class=\"text-cyan-400\">vmess://</code>、<code class=\"text-cyan-400\">trojan://</code>、<code class=\"text-cyan-400\">ss://</code>、<code class=\"text-cyan-400\">hy2://</code> 自建单节点或多节点链接。</p>", 1))
                  ]),
                  _createElementVNode("div", _hoisted_913, [
                    _createElementVNode("div", null, [
                      _cache[380] || (_cache[380] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1 font-semibold" }, "节点名称前缀 (选填)", -1 /* CACHED */)),
                      _withDirectives(_createElementVNode("input", {
                        "onUpdate:modelValue": $event => ((subForm.prefix) = $event),
                        type: "text",
                        placeholder: "如 VPS 或 机场A",
                        class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3.5 py-2.5 text-xs text-white focus:outline-none focus:border-cyan-500 font-mono"
                      }, null, 8 /* PROPS */, _hoisted_914), [
                        [_vModelText, subForm.prefix]
                      ])
                    ]),
                    _createElementVNode("div", null, [
                      _cache[381] || (_cache[381] = _createElementVNode("label", { class: "text-xs text-slate-400 block mb-1 font-semibold" }, "上游缓存刷新周期", -1 /* CACHED */)),
                      _withDirectives(_createElementVNode("select", {
                        "onUpdate:modelValue": $event => ((subForm.autoRefreshInterval) = $event),
                        class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3.5 py-2.5 text-xs text-white focus:outline-none focus:border-cyan-500 cursor-pointer"
                      }, [
                        _createElementVNode("option", { value: 30 }, "⚡ 每 30 分钟", 8 /* PROPS */, _hoisted_916),
                        _createElementVNode("option", { value: 60 }, "🕒 每 1 小时 (推荐)", 8 /* PROPS */, _hoisted_917),
                        _createElementVNode("option", { value: 180 }, "⏱️ 每 3 小时", 8 /* PROPS */, _hoisted_918),
                        _createElementVNode("option", { value: 360 }, "📅 每 6 小时", 8 /* PROPS */, _hoisted_919),
                        _createElementVNode("option", { value: 720 }, "📆 每 12 小时", 8 /* PROPS */, _hoisted_920),
                        _createElementVNode("option", { value: 1440 }, "🗓️ 每 24 小时", 8 /* PROPS */, _hoisted_921),
                        _createElementVNode("option", { value: 0 }, "🚫 仅手动刷新（进程重启后重新拉取）", 8 /* PROPS */, _hoisted_922)
                      ], 8 /* PROPS */, _hoisted_915), [
                        [_vModelSelect, subForm.autoRefreshInterval]
                      ]),
                      _cache[382] || (_cache[382] = _createElementVNode("p", { class: "text-[10px] text-slate-500 mt-1" }, "客户端请求订阅时检查缓存；到期后重新拉取上游，不是后台定时任务。", -1 /* CACHED */))
                    ])
                  ]),
                  _createCommentVNode(" 订阅启用/停用开关 "),
                  _createElementVNode("div", _hoisted_923, [
                    _createElementVNode("div", null, [
                      _createElementVNode("div", _hoisted_924, [
                        _cache[383] || (_cache[383] = _createElementVNode("span", null, "启用此订阅源", -1 /* CACHED */)),
                        _createElementVNode("span", {
                          class: _normalizeClass(["text-[10px] font-normal px-2 py-0.5 rounded-full", subForm.enabled ? 'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20' : 'bg-slate-900 text-slate-500 border border-slate-800'])
                        }, _toDisplayString(subForm.enabled ? '🟢 参与节点聚合' : '⏸️ 已暂停聚合'), 3 /* TEXT, CLASS */)
                      ]),
                      _cache[384] || (_cache[384] = _createElementVNode("p", { class: "text-[10px] text-slate-500 mt-0.5" }, "停用后该订阅源的节点将不会进入生成的聚合订阅与分流策略中", -1 /* CACHED */))
                    ]),
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (subForm.enabled = !subForm.enabled),
                      class: _normalizeClass([subForm.enabled ? 'bg-emerald-500/20 border-emerald-500/40 text-emerald-300' : 'bg-slate-900 border-slate-800 text-slate-500', "px-3 py-1.5 rounded-xl border text-xs font-bold flex items-center gap-1.5 transition-all cursor-pointer select-none"])
                    }, [
                      _createElementVNode("span", {
                        class: _normalizeClass([subForm.enabled ? 'bg-emerald-400' : 'bg-slate-600', "w-2 h-2 rounded-full inline-block"])
                      }, null, 2 /* CLASS */),
                      _createElementVNode("span", null, _toDisplayString(subForm.enabled ? '已启用' : '已停用'), 1 /* TEXT */)
                    ], 10 /* CLASS, PROPS */, _hoisted_925)
                  ]),
                  _createCommentVNode(" 到期时间设置 (带暗黑日历选择框与快捷预设) "),
                  _createElementVNode("div", _hoisted_926, [
                    _createElementVNode("div", _hoisted_927, [
                      _createElementVNode("label", _hoisted_928, [
                        _cache[385] || (_cache[385] = _createElementVNode("span", null, "📅 到期时间 (选填)", -1 /* CACHED */)),
                        (subTestResult && subTestResult.userInfo && subTestResult.userInfo.expire)
                          ? (_openBlock(), _createElementBlock("span", _hoisted_929, " ✨ 上游已自动识别 "))
                          : _createCommentVNode("v-if", true)
                      ]),
                      _cache[386] || (_cache[386] = _createElementVNode("span", { class: "text-[11px] text-slate-500" }, "留空则自动读取上游", -1 /* CACHED */))
                    ]),
                    _createElementVNode("div", _hoisted_930, [
                      _createCommentVNode(" 左侧日历图标 (浮于输入框上方，点击透传触发系统日历选择器) "),
                      _cache[387] || (_cache[387] = _createElementVNode("span", { class: "absolute left-3 flex items-center pointer-events-none text-cyan-400 z-10" }, [
                        _createElementVNode("svg", {
                          class: "w-4 h-4",
                          fill: "none",
                          stroke: "currentColor",
                          viewBox: "0 0 24 24"
                        }, [
                          _createElementVNode("path", {
                            "stroke-linecap": "round",
                            "stroke-linejoin": "round",
                            "stroke-width": "2",
                            d: "M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z"
                          })
                        ])
                      ], -1 /* CACHED */)),
                      _withDirectives(_createElementVNode("input", {
                        id: "subExpireInput",
                        "onUpdate:modelValue": $event => ((subForm.customExpire) = $event),
                        type: "date",
                        style: {"color-scheme":"dark"},
                        class: "left-calendar-input w-full bg-slate-950 border border-slate-800 rounded-xl pl-9 pr-20 py-2.5 text-xs text-cyan-300 focus:outline-none focus:border-cyan-500 font-mono cursor-pointer transition-colors relative z-0"
                      }, null, 8 /* PROPS */, _hoisted_931), [
                        [_vModelText, subForm.customExpire]
                      ]),
                      _createElementVNode("div", _hoisted_932, [
                        (subForm.customExpire)
                          ? (_openBlock(), _createElementBlock("button", {
                              key: 0,
                              type: "button",
                              onClick: $event => (subForm.customExpire = ''),
                              class: "text-[10px] bg-slate-800 hover:bg-slate-700 text-slate-400 hover:text-white px-2 py-1 rounded-lg transition-colors cursor-pointer",
                              title: "清除自定义日期，恢复默认永久/上游"
                            }, " 清空 ", 8 /* PROPS */, _hoisted_933))
                          : _createCommentVNode("v-if", true)
                      ])
                    ]),
                    _createCommentVNode(" 快捷日期预设药丸按钮 (精细排版) "),
                    _createElementVNode("div", _hoisted_934, [
                      _createElementVNode("div", _hoisted_935, [
                        _cache[388] || (_cache[388] = _createElementVNode("span", { class: "text-slate-500 text-[10px] mr-0.5" }, "快捷预设:", -1 /* CACHED */)),
                        _createElementVNode("button", {
                          type: "button",
                          onClick: $event => (setExpirePreset(1)),
                          class: "px-2 py-0.5 bg-slate-900 hover:bg-slate-800 text-slate-300 hover:text-cyan-300 rounded-lg border border-slate-800 transition-colors cursor-pointer"
                        }, " +1个月 ", 8 /* PROPS */, _hoisted_936),
                        _createElementVNode("button", {
                          type: "button",
                          onClick: $event => (setExpirePreset(3)),
                          class: "px-2 py-0.5 bg-slate-900 hover:bg-slate-800 text-slate-300 hover:text-cyan-300 rounded-lg border border-slate-800 transition-colors cursor-pointer"
                        }, " +3个月 ", 8 /* PROPS */, _hoisted_937),
                        _createElementVNode("button", {
                          type: "button",
                          onClick: $event => (setExpirePreset(6)),
                          class: "px-2 py-0.5 bg-slate-900 hover:bg-slate-800 text-slate-300 hover:text-cyan-300 rounded-lg border border-slate-800 transition-colors cursor-pointer"
                        }, " +半年 ", 8 /* PROPS */, _hoisted_938),
                        _createElementVNode("button", {
                          type: "button",
                          onClick: $event => (setExpirePreset(12)),
                          class: "px-2 py-0.5 bg-slate-900 hover:bg-slate-800 text-slate-300 hover:text-cyan-300 rounded-lg border border-slate-800 transition-colors cursor-pointer"
                        }, " +1年 ", 8 /* PROPS */, _hoisted_939)
                      ]),
                      _createElementVNode("button", {
                        type: "button",
                        onClick: $event => (subForm.customExpire = ''),
                        class: _normalizeClass([!subForm.customExpire ? 'bg-cyan-500/10 text-cyan-300 border-cyan-500/30 font-semibold' : 'bg-slate-900 text-slate-400 border-slate-800 hover:text-white', "px-2 py-0.5 rounded-lg border transition-colors cursor-pointer text-[11px]"])
                      }, " ♾️ 默认永久 / 上游 ", 10 /* CLASS, PROPS */, _hoisted_940)
                    ])
                  ]),
                  _createCommentVNode(" 默认国家/地区指定 (可选) "),
                  _createElementVNode("div", null, [
                    _cache[390] || (_cache[390] = _createElementVNode("label", { class: "block text-xs font-semibold text-slate-400 mb-1 flex items-center justify-between" }, [
                      _createElementVNode("span", null, "默认国家 / 地区 (可选)"),
                      _createElementVNode("span", { class: "text-[10px] text-slate-500 font-normal" }, "当节点无地区且无法IP定位时兜底")
                    ], -1 /* CACHED */)),
                    _withDirectives(_createElementVNode("select", {
                      "onUpdate:modelValue": $event => ((subForm.defaultRegion) = $event),
                      class: "w-full bg-slate-950 border border-slate-800 rounded-xl px-3.5 py-2.5 text-xs text-white focus:outline-none focus:border-cyan-500 transition-colors cursor-pointer"
                    }, [...(_cache[389] || (_cache[389] = [
                      _createStaticVNode("<option value=\"\">🤖 智能多国家自动识别 (按节点特征分别识别 · 机场推荐)</option><option disabled class=\"text-slate-500 font-bold bg-slate-900\">── 仅单地区自建 VPS 建议强制整源锁定 ──</option><option value=\"US\">🔒 强制整源锁定: 🇺🇸 美国 (United States)</option><option value=\"HK\">🔒 强制整源锁定: 🇭🇰 中国香港 (Hong Kong)</option><option value=\"JP\">🔒 强制整源锁定: 🇯🇵 日本 (Japan)</option><option value=\"SG\">🔒 强制整源锁定: 🇸🇬 新加坡 (Singapore)</option><option value=\"TW\">🔒 强制整源锁定: 🇹🇼 中国台湾 (Taiwan)</option><option value=\"KR\">🔒 强制整源锁定: 🇰🇷 韩国 (Korea)</option><option value=\"GB\">🔒 强制整源锁定: 🇬🇧 英国 (United Kingdom)</option><option value=\"DE\">🔒 强制整源锁定: 🇩🇪 德国 (Germany)</option><option value=\"FR\">🔒 强制整源锁定: 🇫🇷 法国 (France)</option><option value=\"CA\">🔒 强制整源锁定: 🇨🇦 加拿大 (Canada)</option><option value=\"AU\">🔒 强制整源锁定: 🇦🇺 澳大利亚 (Australia)</option>", 13)
                    ]))], 8 /* PROPS */, _hoisted_941), [
                      [_vModelSelect, subForm.defaultRegion]
                    ])
                  ]),
                  _createCommentVNode(" 测试解析结果展示 "),
                  subTestResult
                    ? (_openBlock(), _createElementBlock("div", _hoisted_942, [
                        _createElementVNode("div", _hoisted_943, [
                          _createElementVNode("span", _hoisted_944, [
                            _createElementVNode("span", null, "✅ 成功解析出 " + _toDisplayString(subTestResult.nodesCount) + " 个节点", 1 /* TEXT */)
                          ]),
                          (subTestResult.sourceType)
                            ? (_openBlock(), _createElementBlock("span", _hoisted_945, " 🏷️ 识别源: " + _toDisplayString(subTestResult.sourceType), 1 /* TEXT */))
                            : _createCommentVNode("v-if", true)
                        ]),
                        _createCommentVNode(" 识别到的国家/地区分布标签 "),
                        (subTestResult.detectedCountries && subTestResult.detectedCountries.length > 0)
                          ? (_openBlock(), _createElementBlock("div", _hoisted_946, [
                              _cache[391] || (_cache[391] = _createElementVNode("span", { class: "text-[11px] text-slate-400 font-medium" }, "📍 识别地区:", -1 /* CACHED */)),
                              (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(subTestResult.detectedCountries, (c) => {
                                return (_openBlock(), _createElementBlock("span", {
                                  key: c.label,
                                  class: "text-[11px] font-medium bg-slate-900 border border-slate-800 px-2 py-0.5 rounded-lg text-slate-200"
                                }, [
                                  _createTextVNode(_toDisplayString(c.label) + " ", 1 /* TEXT */),
                                  _createElementVNode("span", _hoisted_947, "(" + _toDisplayString(c.count) + ")", 1 /* TEXT */)
                                ]))
                              }), 128 /* KEYED_FRAGMENT */))
                            ]))
                          : _createCommentVNode("v-if", true),
                        _createCommentVNode(" 流量配额与到期 "),
                        (subTestResult.userInfo)
                          ? (_openBlock(), _createElementBlock("div", _hoisted_948, [
                              _createElementVNode("span", null, "📊 流量配额: " + _toDisplayString(formatBytes(subTestResult.userInfo.total)) + " (已用 " + _toDisplayString(formatBytes(subTestResult.userInfo.used)) + ")", 1 /* TEXT */),
                              (subTestResult.userInfo.expire)
                                ? (_openBlock(), _createElementBlock("span", _hoisted_949, " ⏳ 到期日: " + _toDisplayString(formatDate(new Date(subTestResult.userInfo.expire).toISOString())), 1 /* TEXT */))
                                : (_openBlock(), _createElementBlock("span", _hoisted_950, " ♾️ 到期: 永久有效 "))
                            ]))
                          : _createCommentVNode("v-if", true),
                        _createCommentVNode(" 节点样本预览 (带国家、类型和名称) "),
                        (subTestResult.sampleNodes && subTestResult.sampleNodes.length > 0)
                          ? (_openBlock(), _createElementBlock("div", _hoisted_951, [
                              _cache[392] || (_cache[392] = _createElementVNode("div", { class: "text-[10px] text-slate-400 font-medium flex items-center justify-between" }, [
                                _createElementVNode("span", null, "节点预览示例:"),
                                _createElementVNode("span", { class: "text-[10px] text-slate-500 font-normal" }, "已应用国旗注入与地区识别")
                              ], -1 /* CACHED */)),
                              _createElementVNode("div", _hoisted_952, [
                                (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(subTestResult.sampleNodes, (n, idx) => {
                                  return (_openBlock(), _createElementBlock("div", {
                                    key: idx,
                                    class: "bg-slate-900/80 px-2.5 py-1 rounded-lg border border-slate-800/80 flex items-center justify-between gap-2 text-[11px]"
                                  }, [
                                    _createElementVNode("div", _hoisted_953, [
                                      _createElementVNode("span", null, _toDisplayString(n.formatted), 1 /* TEXT */)
                                    ]),
                                    _createElementVNode("div", _hoisted_954, [
                                      (n.country)
                                        ? (_openBlock(), _createElementBlock("span", _hoisted_955, _toDisplayString(n.country), 1 /* TEXT */))
                                        : _createCommentVNode("v-if", true),
                                      _createElementVNode("span", _hoisted_956, _toDisplayString(n.type), 1 /* TEXT */)
                                    ])
                                  ]))
                                }), 128 /* KEYED_FRAGMENT */))
                              ])
                            ]))
                          : _createCommentVNode("v-if", true)
                      ]))
                    : _createCommentVNode("v-if", true)
                ]),
                _createElementVNode("div", _hoisted_957, [
                  _createElementVNode("button", {
                    type: "button",
                    onClick: testSubLink,
                    disabled: subTesting || !subForm.url,
                    class: "px-3.5 py-2 bg-slate-800 hover:bg-slate-700 disabled:opacity-50 text-cyan-400 text-xs rounded-xl font-medium transition-colors cursor-pointer"
                  }, _toDisplayString(subTesting ? '测试连接中...' : '⚡ 测试并解析'), 9 /* TEXT, PROPS */, _hoisted_958),
                  _createElementVNode("div", _hoisted_959, [
                    _createElementVNode("button", {
                      type: "button",
                      onClick: $event => (showSubModal = false),
                      class: "px-4 py-2 bg-slate-800 hover:bg-slate-700 text-slate-300 text-xs rounded-xl font-medium transition-colors cursor-pointer"
                    }, " 取消 ", 8 /* PROPS */, _hoisted_960),
                    _cache[393] || (_cache[393] = _createElementVNode("button", {
                      type: "submit",
                      class: "px-5 py-2 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white text-xs font-semibold rounded-xl shadow-lg shadow-cyan-500/20 transition-all cursor-pointer"
                    }, " 保存订阅源 ", -1 /* CACHED */))
                  ])
                ])
              ], 40 /* PROPS, NEED_HYDRATION */, _hoisted_909)
            ])
          ]))
        : _createCommentVNode("v-if", true),
      _createCommentVNode(" JS 脚本逆向导入弹窗 "),
      showJsImportModal
        ? (_openBlock(), _createElementBlock("div", _hoisted_961, [
            _createElementVNode("div", _hoisted_962, [
              _createElementVNode("div", _hoisted_963, [
                _cache[394] || (_cache[394] = _createElementVNode("div", { class: "flex items-center gap-2" }, [
                  _createElementVNode("span", { class: "text-cyan-400 text-lg" }, "📥"),
                  _createElementVNode("div", null, [
                    _createElementVNode("h3", { class: "text-base font-bold text-white" }, "从 Clash / Mihomo JS 预处理脚本智能反向导入"),
                    _createElementVNode("p", { class: "text-xs text-slate-400" }, "将脚本中的域名、进程、IP、DNS及加速配置自动解析并映射到 GUI 可视化选项")
                  ])
                ], -1 /* CACHED */)),
                _createElementVNode("button", {
                  onClick: $event => (showJsImportModal = false),
                  class: "text-slate-400 hover:text-white text-xl p-1 leading-none"
                }, "×", 8 /* PROPS */, _hoisted_964)
              ]),
              _createElementVNode("div", _hoisted_965, [
                _cache[395] || (_cache[395] = _createElementVNode("label", { class: "text-xs text-slate-300 font-semibold mb-1.5 block" }, "请粘贴完整的 function main(config, profileName) { ... } 脚本：", -1 /* CACHED */)),
                _withDirectives(_createElementVNode("textarea", {
                  "onUpdate:modelValue": $event => ((jsImportInput) = $event),
                  placeholder: "// 粘贴你的 Clash / Mihomo 预处理脚本代码...\nfunction main(config, profileName) {\n  // 规则列表...\n  return config;\n}",
                  class: "flex-1 w-full bg-slate-950 border border-slate-800 rounded-xl p-3.5 text-xs text-cyan-300 font-mono focus:outline-none focus:border-cyan-500 custom-scrollbar resize-none leading-relaxed"
                }, null, 8 /* PROPS */, _hoisted_966), [
                  [_vModelText, jsImportInput]
                ])
              ]),
              _createElementVNode("div", _hoisted_967, [
                _cache[397] || (_cache[397] = _createElementVNode("span", { class: "text-[11px] text-slate-500" }, "提示：解析后会自动更新 GUI 各分类，请在确认后点击【保存发布】生效", -1 /* CACHED */)),
                _createElementVNode("div", _hoisted_968, [
                  _createElementVNode("button", {
                    onClick: $event => (showJsImportModal = false),
                    class: "px-4 py-2 bg-slate-800 hover:bg-slate-700 text-slate-300 text-xs rounded-xl font-medium transition-colors cursor-pointer"
                  }, " 取消 ", 8 /* PROPS */, _hoisted_969),
                  _createElementVNode("button", {
                    onClick: handleJsImport,
                    class: "px-5 py-2 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-white text-xs font-semibold rounded-xl shadow-lg shadow-cyan-500/20 transition-all flex items-center gap-1.5 cursor-pointer"
                  }, [...(_cache[396] || (_cache[396] = [
                    _createElementVNode("svg", {
                      class: "w-3.5 h-3.5",
                      fill: "none",
                      stroke: "currentColor",
                      viewBox: "0 0 24 24"
                    }, [
                      _createElementVNode("path", {
                        "stroke-linecap": "round",
                        "stroke-linejoin": "round",
                        "stroke-width": "2",
                        d: "M13 10V3L4 14h7v7l9-11h-7z"
                      })
                    ], -1 /* CACHED */),
                    _createElementVNode("span", null, "开始智能解析并导入", -1 /* CACHED */)
                  ]))], 8 /* PROPS */, _hoisted_970)
                ])
              ])
            ])
          ]))
        : _createCommentVNode("v-if", true),
      _createCommentVNode(" 弹窗通知组件 "),
      (toast.show)
        ? (_openBlock(), _createElementBlock("div", {
            key: 10,
            class: _normalizeClass([toast.type === 'error' ? 'bg-rose-500 text-white' : 'bg-emerald-500 text-slate-950 font-bold', "fixed bottom-6 right-6 px-5 py-3 rounded-2xl shadow-2xl transition-all transform duration-300 z-50 text-xs sm:text-sm flex items-center gap-2"])
          }, [
            _createElementVNode("span", null, _toDisplayString(toast.message), 1 /* TEXT */)
          ], 2 /* CLASS */))
        : _createCommentVNode("v-if", true)
    ], 64 /* STABLE_FRAGMENT */))
  }
}
})(Vue);
