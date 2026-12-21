const { execFileSync } = require("node:child_process");

// ==================================================
// Commit Types
// ==================================================

const types = [
  { value: "feat", name: "✨ feat      新增功能", emoji: "✨" },
  { value: "fix", name: "🐛 fix       修复缺陷", emoji: "🐛" },
  { value: "refactor", name: "♻️  refactor  代码重构", emoji: "♻️" },
  { value: "perf", name: "⚡ perf      性能优化", emoji: "⚡" },
  { value: "style", name: "💄 style     代码格式调整", emoji: "💄" },
  { value: "docs", name: "📝 docs      文档修改", emoji: "📝" },
  { value: "test", name: "✅ test      测试相关", emoji: "✅" },
  { value: "build", name: "📦 build     构建及依赖调整", emoji: "📦" },
  { value: "ci", name: "👷 ci        持续集成调整", emoji: "👷" },
  { value: "chore", name: "🔧 chore     其他维护工作", emoji: "🔧" },
  { value: "revert", name: "⏪ revert    回退提交", emoji: "⏪" },
];

// ==================================================
// Libraries
// ==================================================

const libraries = {
  "common-config": "公共配置库",
  "common-db": "公共数据库访问库",
  "common-grpc": "公共 gRPC 接口库",
  "common-kafka": "公共 Kafka 消息库",
  "common-macro": "公共宏库",
  "common-misc": "公共辅助功能库",
  "common-type": "公共类型库",
  "common-util": "公共工具库",
  "common-we-chat-pay": "公共微信支付库",
  "common-web": "公共 Web 服务库",
  "common-ws": "公共 WebSocket 服务库",
  "internal-clients": "内部服务客户端库",
};

// ==================================================
// Scope Utilities
// ==================================================

const createScopeDefinitions = (definitions) =>
  Object.entries(definitions)
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([value, description]) => ({
      value,
      description,
      patterns: [new RegExp(`^lib/${value}/`)],
    }));

// ==================================================
// Scope Definitions
// ==================================================

const scopeDefinitions = [
  // 公共基础库及内部客户端
  ...createScopeDefinitions(libraries),

  // 基础设施
  {
    value: "infra",
    description: "基础设施",
    patterns: [
      /(^|\/)(infra|docker|deploy|scripts)\//,
      /(^|\/)Dockerfile$/,
      /(^|\/)docker-compose[^/]*$/,
    ],
  },

  // 工作空间
  {
    value: "workspace",
    description: "工作空间",
    patterns: [
      /^Cargo\.toml$/,
      /^Cargo\.lock$/,
      /^\.cargo\//,
      /^\.vscode\//,
      /^cz\.config\.cjs$/,
    ],
  },
];

// ==================================================
// Scope Display
// ==================================================

const scopeNameWidth = Math.max(
  ...scopeDefinitions.map(({ value }) => value.length),
);

const scopes = scopeDefinitions.map(({ value, description }) => ({
  value,
  name: `${value.padEnd(scopeNameWidth + 2)}${description}`,
}));

// ==================================================
// Git Staged Files
// ==================================================

const getStagedFiles = () =>
  execFileSync("git", ["diff", "--cached", "--name-only", "-z"], {
    cwd: __dirname,
    encoding: "utf8",
  })
    .split("\0")
    .filter(Boolean);

// ==================================================
// Auto Detect Scopes
// ==================================================

const detectScopes = () => {
  const files = getStagedFiles();

  return scopeDefinitions
    .filter(({ patterns }) =>
      files.some((file) => patterns.some((pattern) => pattern.test(file))),
    )
    .map(({ value }) => value)
    .reverse();
};

// ==================================================
// CZG Configuration
// ==================================================

module.exports = {
  // 交互提示
  messages: {
    type: "请选择提交类型：",
    scope: "请选择影响范围（空格多选，回车确认）：",
    subject: "请输入提交描述：",
    confirmCommit: "确认提交以上内容？",
  },

  // 提交类型
  types,

  // 影响范围
  scopes,

  // 允许多选影响范围
  enableMultipleScopes: true,

  // 影响范围连接符
  scopeEnumSeparator: " & ",

  // 禁止自定义影响范围
  allowCustomScopes: false,

  // 禁止影响范围为空
  allowEmptyScopes: false,

  // 自动识别默认影响范围
  defaultScope: detectScopes(),

  // 不自动转换描述首字母为大写
  upperCaseSubject: false,

  // 提交描述长度限制
  subjectLimit: 100,

  // 提交消息包含 Emoji
  useEmoji: true,

  // Emoji 位于提交消息左侧
  emojiAlign: "left",

  // 禁用破坏性变更
  markBreakingChangeMode: false,
  allowBreakingChanges: [],

  // 跳过非必要问题
  skipQuestions: ["body", "breaking", "footerPrefix", "footer"],

  // 提交确认颜色高亮
  confirmColorize: true,
};
