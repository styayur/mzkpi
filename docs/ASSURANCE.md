# Assurance · 施工与验证

基线为 [Serendipity](https://github.com/styayur/mzkpi/releases/tag/v0.3.0) 的 74f0775。风险按 R3 处理，涉及播放与外发授权。沿用 [Pi](https://github.com/earendil-works/pi/tree/main/packages/agent) 的工具隔离思路，并参考 [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/LLM_Prompt_Injection_Prevention_Cheat_Sheet.html) 的工具参数和权限检查。未引入新依赖或修改 mzk。

## 操作边界

旧版未知意图能进入开放工具集，筛选词允许子串。新版先匹配完整动作、引号范围与尾部，再逐项核对允许的工具和完整参数。未识别请求停止。明确控制和斜线命令直接调用本机工具。/play 与 /search 后的内容视为字面参数。自然语言建议使用引号。无引号的短词仍有语言歧义，不能保证任意语言的安全理解。提及服务名称不足以联网。使用 /jamendo 或明确的 Play on Jamendo jazz 等播放句式，另需 --online 及客户端 ID。

/imagine 先试模型线索，再试用户以 | 给出的本地词，仍优先未近期播放的候选。source 记录 ai、local_after_ai、local_protocol_fallback、local 或 open。模型和本地词重合时走模型分支，不能据此证明增益。仅启用 imagine_fallback 且有本地词时，可在规定格式错误后降级。拒绝、越权工具、网络故障、曲库异常与未确认播放均不会发起第二次播放。中断为 cancelled，退出码 130，无法撤销已发出的操作。无匹配则停止。

## 对照

Windows 模拟 141 条，其中 75 条正例，66 条拒绝或过期调用。v0.3.0 正确计划 75/75，拒绝 52/141，错误计划 14/141。初版候选为 75/75、66/141、0/141。正例模型按脚本返回正确提案。错误指错误计划，未发送真实播放。独立保留集、冻结提交、原生 CI、设备与模型结果见[发行记录](https://github.com/styayur/mzkpi/releases/tag/v0.3.1)。继续研究复杂语句的澄清交互、主题抽样与词汇覆盖。
