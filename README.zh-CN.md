# mzkPi

用自然语言点一首歌。mzkPi 负责理解需求、调用工具和随机抽样，[mzk](https://github.com/styayur/mzk/releases/tag/v0.1.0-alpha.4) 负责搜索和控制独立运行的 mpv。借鉴 [Pi](https://pi.dev/) 的供应商接口、工具循环和会话思路，独立开发，未获 Pi 官方背书。

[下载](https://github.com/styayur/mzkpi/releases) · [English](README.md)

## 快速上手

从同一发行页下载 Windows 或 Linux x86-64 压缩包和 `SHA256SUMS`，核对压缩包的 SHA-256 后再解压。将 mzkpi、另行安装的 mzk 0.1.0-alpha.4 和 mpv 0.40+ 加入 PATH，也可用 MZKPI_MZK、MZK_MPV 指定后两者的绝对路径。PowerShell 7 示例如下。

```powershell
mzk library add "$HOME/Music"
mzkpi doctor
mzkpi --random --dry-run
mzkpi --random
```

最后两条命令都不需要模型。倒数第二条只检查候选，最后一条才会播放。自然语言模式通过环境变量 OPENAI_API_KEY 获取密钥。使用兼容 Chat Completions 工具调用的网关时，复制 config.example.json，填写含 /v1 的 base_url、model、key_env（只填变量名）、timeout_secs（1–180 秒）、max_rounds（1–12 轮），将 MZKPI_CONFIG 指向副本。仅回环地址允许 HTTP 或空变量名。

```powershell
mzkpi config
mzkpi --dry-run -p "随机播放本地钢琴曲"
mzkpi --skill music-exploration -p "探索本地 jazz"
mzkpi --json -p "暂停"
mzkpi
```

输入 /help 查看交互命令，/model 查看当前模型，/exit 退出。模型收到本次请求和策略。同一轮后续调用还可能带上匹配数或播放器状态，不回传旧点播。/another 与 /different 在本地继承筛选条件。再次点播请明确歌名。识别为状态或搜索的请求只读，状态提问遇到模型漏调或误调时可退回本地只读查询，JSON 标注 local_status_fallback，不计入模型命中。查状态可直接用 /status。预演可能调用模型和查询曲库，但不会更改播放状态。按 Ctrl+C 可取消正在处理的请求，无法撤回已经发出的操作。退出码 0 表示成功，1 表示操作失败，2 表示参数错误，130 表示中断。

交互中可说“随机来一首”“再来一首类似的”（按推断艺术家）“不要刚才那个艺术家”“扩大探索范围”“回到完全随机”。艺术家条件仅用于当前请求。用 /preferences 查看短期状态，/clear 清除。不会自动保存偏好。可选 JSON 策略调整去重窗口及多样性。

无需模型可用 `/play 完整曲名`、`/search 关键词`、`/pause`、`/resume`、`/stop`、`/status`、`/random`。自然语言请用书名号标明曲名。仅提到 Jamendo 不授权播放。详见[可靠性设计](docs/ASSURANCE.md)。

仅在当前请求明确授权、提供客户端 ID 并启用 `--online` 时才使用 Jamendo。运行 `/jamendo 关键词`。模型服务可能收费，见[安全说明](SECURITY.md)。

点播建议用书名号标出一个完整曲名，搜索尽量使用简短的字面关键词。否定、选择和疑问表达可能被拒绝，包括部分礼貌请求。未识别的表达仍可能生成错误计划，有疑问请先用 --dry-run。异常退出后，共享保护期最长持续到发起请求后 45 秒。断流后缓存耗尽可能结束播放，不会自动续播。详见[验证范围](docs/VERIFICATION.md)。

mzk 的有限恢复失败后，同一用户状态目录下的多个进程共享冷却。连接中断或超时暂停新在线请求 5 秒，限流时暂停 60 秒。并发请求只允许一个进入 mzk，状态目录不可用时退回会话冷却。本地播放仍可用。不会自动重放播放器命令。

距离控制绕行概率。主题外只有一首时，拉远距离可能更容易重复。/back 只切换方向，接着用 /near 选曲。多词去重以每组为限，绕行比较和场景词统计以整个曲库为限。超过四页时不把部分目录当作全集。

## 选择偶遇的距离

```text
/drift 夜晚
/distance 0.7
/drift
沿着听
走远点
/associate 暴雨中的海面
/trail
/back
/near
/random
```

新线索先在主题内播放。单独输入 /drift 时，按设定概率离开一次，默认 0.25。/near 沿着听，/far 放开主题，已知上一位艺术家时排除对方。曲库不超过 1,024 首时，还优先选新曲、避开可见线索、跨专辑。只比较文字，不推断听感。

/trail 查看最近八个方向，/trail 2 选择第二个，/back 回到上个方向，/leave 离开主题。切换方向不会自动播放。/trail clear 清空路径，/random 重置会话，--random 仍独立运行。

/drift 支持夜晚、雨天、安静、紧张、爵士、钢琴，或用 `/drift 河流 | 海 | ocean` 自定最多四词。各组不超过 1,024 首时按 ID 去重，照顾小组。超出则用 mzk 全库抽样。JSON 的 total 是选中词的命中数或绕行候选数。见[设计与实验](docs/REFINEMENT.md)。

/associate 在本机联想。配置模型后可用 `/imagine 暴雨中的海面 | ocean`，只把场景发给模型。本地验证模型建议，可能使用关联词或场景线索。开启 `"imagine_fallback":true` 后，规定的格式错误也可退回竖线后的明确本地词。无命中停止。

## Granite 本机兼容模式

在可信的本机 llama.cpp 服务加载 Granite 3.3 Instruct 后，可把 MZKPI_CONFIG 指向以下 JSON。端口和模型别名应与本机服务一致。

```json
{"base_url":"http://127.0.0.1:18741/v1","model":"local","key_env":"","granite_tools":true}
```

默认使用标准 Chat Completions。兼容开关只允许回环服务。对识别出的意图限定工具名，只接受完整、单项且参数合法的调用数组。建议先用 --dry-run 验证。简单筛选、明确点播和状态问题会先规范措辞，程序再按原请求复查播放参数。跨进程状态路径见[兼容说明](docs/MZK_COMPATIBILITY.md)。

## 弱网与模型

只有显式传入 --online 并提供自己的 JAMENDO_CLIENT_ID 才能调用 Jamendo。使用 mzk Alpha 4 时，元数据查询遇到临时错误最多重试一次，限流和服务端拒绝会直接返回。播放结果不确定时，先用 mzk player status 检查。doctor 中的 jamendo_recovery_supported 表示程序能力，jamendo 表示本次授权和凭据是否就绪。

建议使用支持 Chat Completions 结构化工具调用的模型。普通文本中的命令不会执行。详见[实测记录](docs/VERIFICATION.md)。

## 工具边界

支持本地搜索计数、唯一标题精确点歌、按字面条件全库随机、状态、暂停、继续和停止。机器接口 v1 覆盖所有合格曲目，按引用复查播放。探索会尽量排除最近八首，近期艺术家权重为四分之一。候选耗尽时只放宽近期曲目限制。旧 mzk Alpha 2 适配器仍有前 40 条和编号变化的限制。不保证情绪、人声或 BPM。每次播放一首，不支持跳曲。

仅在设置 JAMENDO_CLIENT_ID 且传入 --online 时允许 Jamendo 模糊点歌，限个人非商业使用，请阅读 [音源条件](https://github.com/styayur/mzk/blob/main/docs/PROVIDER.md)。参见[验证记录](docs/VERIFICATION.md)和[自定义策略](docs/SKILLS.md)。

mpv 版本以 v 开头时请使用 mzk 0.1.0-alpha.4。doctor 检查 IPC 和音频选项。预演会检查本地候选，--random 完全跳过模型配置。

[MIT](LICENSE)
