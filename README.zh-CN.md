# mzkPi · Assurance

无需模型可用 `/play 完整曲名`、`/search 关键词`、`/pause`、`/resume`、`/stop`、`/status`、`/random`。自然语言请用书名号标明曲名。仅提到 Jamendo 不授权播放。详见[可靠性设计](docs/ASSURANCE.md)。

[下载](https://github.com/styayur/mzkpi/releases) · [English](README.md)

用自然语言点一首歌。mzkPi 负责理解需求、调用工具和随机抽样，[mzk](https://github.com/styayur/mzk/releases/tag/v0.1.0-alpha.4) 负责搜索和控制独立运行的 mpv。借鉴 [Pi](https://pi.dev/) 的供应商接口、工具循环和会话思路，独立开发，未获 Pi 官方背书。

点播建议用书名号标出一个完整曲名，搜索尽量使用简短的字面关键词。否定、选择和疑问表达可能被拒绝，包括部分礼貌请求。未识别的表达仍可能生成错误计划，有疑问请先用 --dry-run。异常退出后，共享保护期最长持续到发起请求后 45 秒。断流后缓存耗尽可能结束播放，不会自动续播。详见[验证范围](docs/VERIFICATION.md)。

每次在线请求都需明确提及 Jamendo 或在线播放，并使用 --online 及注册凭据。mzk 的有限恢复失败后，同一用户状态目录下的多个进程共享冷却。连接中断或超时暂停新在线请求 5 秒，限流时暂停 60 秒。并发请求只允许一个进入 mzk，状态目录不可用时退回会话冷却。本地播放仍可用。不会自动重放播放器命令。

## 沿着一个词走，再拐个弯

使用 mzk Alpha 4，进入 mzkpi 交互模式。加 --dry-run 可先预演。

```text
/drift 夜晚
沿着听
走远点
沿着听
/preferences
/random
```

夜晚、雨天、安静、紧张、爵士和钢琴有内置联想。也可用 `/drift 河流 | 海 | ocean` 自定最多四条字面线索。随机决定先试哪个词，所有词都找不到新曲时才允许近期重复。/near 沿着线索听。/far 放开主题，已知上位本地艺术家时排除对方。再用 /near 可以回来。直接输入 /drift 或“随风听”，有线索时四分之一概率走出主题，无线索时全库探索。只匹配曲库文字，不保证听感。JSON 的 total 只统计选中词。

配置模型后试试 `/imagine 暴雨中的海面 | ocean`。模型只收到场景，提供一个联想词，无新命中时再试竖线后的本地词。配置 `"imagine_fallback":true` 也允许格式错误后使用该词。/jamendo jazz 仅在 --online 且有凭据时向 mzk 明确提交查询。/clear 或 /random 清空线索。单次可用 `mzkpi --dry-run -p "/drift 夜晚"`。详见[设计与实验](docs/SERENDIPITY.md)。

## Granite 本机兼容模式

在可信的本机 llama.cpp 服务加载 Granite 3.3 Instruct 后，可把 MZKPI_CONFIG 指向以下 JSON。端口和模型别名应与本机服务一致。

```json
{"base_url":"http://127.0.0.1:18741/v1","model":"local","key_env":"","granite_tools":true}
```

默认使用标准 Chat Completions。兼容开关只允许回环服务。对识别出的意图限定工具名，只接受完整、单项且参数合法的调用数组。建议先用 --dry-run 验证。简单筛选、明确点播和状态问题会先规范措辞，程序再按原请求复查播放参数。跨进程状态路径见[兼容说明](docs/MZK_COMPATIBILITY.md)。

## 快速上手

核对 SHA256SUMS，解压 Windows 或 Linux x86-64 包。将 mzkpi、另行安装的 mzk 0.1.0-alpha.4 和 mpv 0.40+ 加入 PATH，也可用 MZKPI_MZK、MZK_MPV 指定后两者的绝对路径。PowerShell 7 示例如下。

```powershell
mzk library add "$HOME/Music"
mzkpi doctor
mzkpi --random
```

上述随机播放无需模型。自然语言模式通过环境变量 OPENAI_API_KEY 获取密钥。使用兼容 Chat Completions 工具调用的网关时，复制 config.example.json，填写含 /v1 的 base_url、model、key_env（只填变量名）、timeout_secs（1–180 秒）、max_rounds（1–12 轮），将 MZKPI_CONFIG 指向副本。仅回环地址允许 HTTP 或空变量名。

```powershell
mzkpi config
mzkpi --dry-run -p "随机播放本地钢琴曲"
mzkpi --skill music-exploration -p "探索本地 jazz"
mzkpi --json -p "暂停"
mzkpi
```

交互支持 /random, /help、/model、/status、/clear、/exit。每轮只向模型发送当前请求和策略，不回传旧点播。/another 与 /different 在本地继承筛选条件。再次点播请明确歌名。识别为状态或搜索的请求只读，状态提问遇到模型漏调或误调时可退回本地只读查询，JSON 标注 local_status_fallback，不计入模型命中。查状态可直接用 /status。预演可能调用模型和查询曲库，但不会更改播放状态。

交互中可说“随机来一首”“再来一首类似的”（按推断艺术家）“不要刚才那个艺术家”“扩大探索范围”“回到完全随机”。艺术家条件仅用于当前请求。用 /preferences 查看短期状态，/clear 清除。不会自动保存偏好。可选 JSON 策略调整去重窗口及多样性。

## 弱网与模型

只有显式传入 --online 并提供自己的 JAMENDO_CLIENT_ID 才能调用 Jamendo。使用 mzk Alpha 4 时，元数据查询遇到临时错误最多重试一次，限流和服务端拒绝会直接返回。播放结果不确定时，先用 mzk player status 检查。doctor 中的 jamendo_recovery_supported 表示程序能力，jamendo 表示本次授权和凭据是否就绪。

建议使用支持 Chat Completions 结构化工具调用的模型。普通文本中的命令不会执行。详见[实测记录](docs/VERIFICATION.md)。

## 工具边界

支持本地搜索计数、唯一标题精确点歌、按字面条件全库随机、状态、暂停、继续和停止。机器接口 v1 覆盖所有合格曲目，按引用复查播放。探索会尽量排除最近八首，近期艺术家权重为四分之一。候选耗尽时只放宽近期曲目限制。旧 mzk Alpha 2 适配器仍有前 40 条和编号变化的限制。不保证情绪、人声或 BPM。每次播放一首，不支持跳曲。

仅在设置 JAMENDO_CLIENT_ID 且传入 --online 时允许 Jamendo 模糊点歌，限个人非商业使用，请阅读 [音源条件](https://github.com/styayur/mzk/blob/main/docs/PROVIDER.md)。参见[验证记录](docs/VERIFICATION.md)和[自定义策略](docs/SKILLS.md)。

mpv 版本以 v 开头时请使用 mzk 0.1.0-alpha.4。doctor 检查 IPC 和音频选项。预演会检查本地候选，--random 完全跳过模型配置。
