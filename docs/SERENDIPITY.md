# Serendipity · 设计与实验

下文记录 0.3.0 的选曲方法与原型实验。后续版本引入了[路径和距离](WANDERLUST.md)，并[扩展了每组可读取的页数](REFINEMENT.md)。

## 想听下一首时

用 /drift 打开一个主题。比如输入紧张，曲库里未必写着这两个字，但可能有 suspense、frantic、battle。候选词是联想，只有字面命中才算证据。用 /far 离开，再用 /near 回去。用户自己定义的词组也能跨语言、跨曲风。相似只表示共享线索。没有推断音频特征、年代或用户喜爱程度。

[音乐检索研究](https://www.cp.jku.at/research/papers/schedl_etal_IUI_2012.pdf)把相关性、多样性和新颖度拆开考虑。[beets random](https://beets.readthedocs.io/en/stable/plugins/random.html)提供按字段均衡抽样。这里先打乱线索顺序，避免大类天然压过小类。重叠命中可能增加一首歌的机会。每个词内仍用 mzk 的全库抽样、近期避重和艺术家降权。每次最多四次 sample，只有 no_match 和近期候选触发下一次读取，最终一次条件播放。索引变化时不重试。较大曲库的多次扫描可能增加等待时间。

借鉴 [Pi Agent](https://github.com/earendil-works/pi/tree/main/packages/agent) 的受约束工具调用。/imagine 仅接受一次 suggest_words 调用，参数只有 query。模型没有播放器权限，不能指定 ID 或切换来源。模型建议可包含最多四个短词，用竖线分隔。附加本地词时最多保留三个建议。候选不持久化。会话中可用 /preferences 查看，/clear 清除。无需存储长期喜好，/random 不读取线索。Jamendo 只处理显式请求，保留原有授权、冷却与来源标注。

## 取舍与实测

隔离曲库使用 [Wesnoth 授权清单](https://github.com/wesnoth/wesnoth/blob/master/copyrights.csv) 中的 12 首 GNU GPL v2+ Ogg。文件逐一比对清单 MD5，只用于本机测试。单一配乐集合不代表日常曲库。紧张的中文原词没有命中，英文联想覆盖五首。未测量主观惊喜率。

Windows 原型使用本机 Granite 3.3 2B 和 llama.cpp。五个场景的三词请求出现三次格式错误和两次无匹配。单词提示的独立协议试验五次均可解析，其中三次命中。样本小且推理有随机性。保留短提示，并允许用户附带可匹配的本地词。不会放宽解析或在失败时擅自播放。

真实模型预演与人工听音、发布包检查分别记录。复核时在隔离环境运行 tests/holdout.py、tests/unseen.py 及 tests/joint.py，按 docs/VERIFICATION.md 区分计划、设备输出与可听性。重点检查近似探索、离开后返回、词组耗尽、无命中和清空会话。
