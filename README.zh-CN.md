# mzkPi · Resonance

[下载](https://github.com/styayur/mzkpi/releases) · [English](README.md)

用自然语言点一首歌。mzkPi 负责理解需求、调用工具和随机抽样，[mzk](https://github.com/styayur/mzk/releases/tag/v0.1.0-alpha.2) 负责搜索和控制独立运行的 mpv。借鉴 [Pi](https://pi.dev/) 的供应商接口、工具循环和会话思路，独立开发，未获 Pi 官方背书。

## 快速上手

核对 SHA256SUMS，解压 Windows 或 Linux x86-64 包。将 mzkpi、另行安装的 mzk 0.1.0-alpha.2 和 mpv 0.40+ 加入 PATH，也可用 MZKPI_MZK、MZK_MPV 指定后两者的绝对路径。PowerShell 7 示例如下。

```powershell
mzk library add "$HOME/Music"
mzkpi doctor
mzkpi --random
```

上述随机播放无需模型。自然语言模式通过环境变量 OPENAI_API_KEY 获取密钥。使用兼容 Chat Completions 工具调用的网关时，复制 config.example.json，填写含 /v1 的 base_url、model、key_env（只填变量名）、timeout_secs（1–180 秒）、max_rounds（1–12 轮），将 MZKPI_CONFIG 指向副本。仅回环地址允许 HTTP 或空变量名。

```powershell
mzkpi config
mzkpi --dry-run -p "随机播放本地钢琴曲"
mzkpi --skill music-exploration -p "在本地 jazz 里探索一首"
mzkpi --json -p "暂停"
mzkpi
```

交互支持 /random, /help、/model、/status、/clear、/exit。保留最近五条播放请求及最新筛选词。模型会收到请求和策略文本。预演可能调用模型和查询曲库，但不会更改播放状态。

## 工具边界

支持本地搜索计数、唯一标题精确点歌、按字面条件全库随机、状态、暂停、继续和停止。探索模式在前 40 条内抽样，尽量排除近期八条点歌和探索记录，近期艺术家权重降到四分之一。曲库变化可能影响编号，不保证情绪、人声或 BPM。每次播放一首，不支持跳曲。

仅在设置 JAMENDO_CLIENT_ID 且传入 --online 时允许 Jamendo 模糊点歌，限个人非商业使用，请阅读 [音源条件](https://github.com/styayur/mzk/blob/main/docs/PROVIDER.md)。真实模型、在线串流和扬声器输出尚未验证。参见[验证记录](docs/VERIFICATION.md)和[自定义策略](docs/SKILLS.md)。

mpv 版本以 v 开头时请使用 mzk 0.1.0-alpha.3。doctor 检查 IPC 和音频选项。预演会检查本地候选，--random 完全跳过模型配置。
