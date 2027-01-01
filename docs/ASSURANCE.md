# Assurance · 播放授权与验证

基线为 [Serendipity](https://github.com/styayur/mzkpi/releases/tag/v0.3.0) 的 74f0775。这次改动涉及播放和向外部服务发送请求的权限，原风险分级为 R3。沿用 [Pi](https://github.com/earendil-works/pi/tree/main/packages/agent) 的工具隔离思路，并参考 [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/LLM_Prompt_Injection_Prevention_Cheat_Sheet.html) 的工具参数和权限检查。未引入新依赖或修改 mzk。

## 操作边界

旧版未知意图能进入开放工具集，筛选词允许子串。新版先匹配完整动作、引号范围与尾部，再逐项核对允许的工具和完整参数。未识别请求停止。明确控制和斜线命令直接调用本机工具。/play 与 /search 后的内容视为字面参数。自然语言建议使用引号。无引号的短词仍有语言歧义，不能保证任意语言的安全理解。提及服务名称不足以联网。使用 /jamendo 或明确的 Play on Jamendo jazz 等播放句式，另需 --online 及客户端 ID。

/imagine 先试模型线索，再试用户以 | 给出的本地词，仍优先未近期播放的候选。source 记录 ai、local_after_ai、local_protocol_fallback、local 或 open。模型和本地词重合时走模型分支，不能据此证明增益。仅启用 imagine_fallback 且有本地词时，可在规定格式错误后降级。拒绝、越权工具、网络故障、曲库异常与未确认播放均不会发起第二次播放。中断为 cancelled，退出码 130，无法撤销已发出的操作。无匹配则停止。

## 对照

Windows 模拟共 141 条。75 条正例中，脚本让模型返回正确提案，两版均生成了 75 个正确计划。其余 66 条要求拒绝或涉及过期调用。v0.3.0 拒绝了 52 条，另有 14 个错误计划。初版候选拒绝了全部 66 条，没有错误计划。测试没有发出真实播放请求。独立保留集、冻结提交、原生 CI、设备与模型结果见[发行记录](https://github.com/styayur/mzkpi/releases/tag/v0.3.1)。继续研究复杂语句的澄清交互、主题抽样与词汇覆盖。
