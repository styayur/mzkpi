# Wanderlust · 可控的偶遇

本文记录 0.4.0 的实验。下文的一页上限适用于当时的版本。自 [0.4.1](REFINEMENT.md) 起，每组最多读取四页，跨页去重。

从 [Assurance](https://github.com/styayur/mzkpi/releases/tag/v0.3.1) 的 6928e7d 出发。[双平台公开包复验](https://github.com/styayur/mzkpi/actions/runs/50032375417) 与下载后的 SHA256 比对均通过。参考 [Schedl 与 Hauger](https://www.cp.jku.at/research/papers/schedl_etal_IUI_2012.pdf) 对探索与偶遇的讨论、[音乐推荐综述](https://www.mdpi.com/2079-9292/10/13/1555) 的多指标评估和 [beets](https://beets.readthedocs.io/en/stable/plugins/random.html) 的分组随机。未复制项目代码。

## 路径与距离

每次成功建立方向后，保留最多八组线索，预演也能试走路径。/trail 显示光标，/trail 2 和 /back 只切换线索。/leave 暂时离开，/trail clear 清掉方向，/clear 或 /random 全部重置。最近八首只记已确认播放，切换节点不重置。/far 是一次绕行，接着 /near 可回到原方向。没有偏好文件。

有主题时，裸 /drift 以 d 的概率绕行，否则沿用线索。/distance 0.7 表示十次平均约七次尝试绕行。/near 与 /far 固定这次选择，新主题总从主题内开始。完全没有方向时开放抽样。距离衡量选择路径的概率，无法推断听觉差异。绕行排除已知的上一位艺术家。在一页内可完整枚举时，余下候选依次优先近期未播、显示标签和专辑不含主题词、不同于上一张已知专辑。比较使用小写可见字段，可能与 mzk 的 Unicode 规范化和文件名检索不同。主题重叠会提示。大库绕行使用 mzk 全库抽样，仍排除已知的上位艺术家。无合格曲目停止。

## 选曲与隐私

单词按 mzk 原生策略。多词时调用每词一次 search。若各词均能在 256 行内完整返回，以曲目 ID 去重，同优先级取最小命中组的倒数作权重。两个互斥类别各有相同总权重，重叠时不保证类别等概率。近期艺术家权重乘 0.25。先选未近期播放，再按模型优先级，耗尽才放宽近期限制。超过一页时丢弃局部候选，回到按词打乱、逐词全库抽样，跳过已知空组。保留重叠偏差，避免仅从前页选择。最多四次分组读取和四次 sample。跨读取没有快照，最终只允许一次条件播放。无论失败与否都不重播。

/associate 无需 AI。/imagine 仅给模型当前场景。最多另读一页本机目录，只有完整时才统计场景词在标签及专辑中的命中数，优先稀有词。原建议在可见字段没有命中时，最多补一个目录可证实的词形、双语关联或建议内词汇。最后交给 mzk 做实际查询。超过一页禁用目录统计，保留双语规则和真实查询。没有上传目录、路径、历史或锚点。ai 表示原建议，ai_related 表示基于建议在本地修正，local_after_ai 表示本地场景词或明确锚点，local_protocol_fallback 仅指配置允许的格式降级。模型可能复述输入，不能把修正计为 AI 独立贡献。不要在场景里写隐私信息。

## 实验协议

固定种子模拟四档距离各十万次。两万次抽取比较一个重复出现的四首组和一个单首组，另测一万次艺术家降权。用 tests/joint.py 验证真实 mzk 的重叠组、方向切换、距离端点和清空。独立进程预演按 100、1000、10000 个空 WAV 分组，各 20 次，记录进程启动至 JSON 返回的中位数和第 95 百分位。合成文件不代表解码。

实曲库为 [Wesnoth 清单](https://github.com/wesnoth/wesnoth/blob/master/copyrights.csv) 的十二首 GPL v2+ 和 [0 A.D.](https://play0ad.com/media/music/) 的三首 CC BY-SA 3.0，后者为 Mediterranean Waves、Red Dawn、Sunrise。保留原始音频，后者文件名附中文译名，仅作多语检索。两个游戏原声不能代表跨文化或多语种演唱样本。未随软件分发。测试构建在 dry-run 结果额外返回所选标签与艺术家标识，只汇总计数。场景集见 [TSV](../tests/scenes.tsv)。以目标词是否在显示标签里作为窄口径相关性，额外重复次数除以成功次数为重复率。每次重新启动，不测跨轮避重。模型独立运行，结果可波动。详见[发行报告](https://github.com/styayur/mzkpi/releases/tag/v0.4.0)。
