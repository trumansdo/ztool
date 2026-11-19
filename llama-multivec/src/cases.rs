//! 评测样本：40 组 query / related / unrelated 三元组。
//!
//! 设计原则：
//! - `unrelated` 尽量是**同领域但不同话题**的「难负例」，而不是毫不相干的句子。
//!   否则 gap 会被虚高，无法反映真实区分能力。
//! - 覆盖多个领域，避免单一领域的措辞偏好影响结论。

pub struct Case {
    pub domain: &'static str,
    pub query: &'static str,
    pub related: &'static str,
    pub unrelated: &'static str,
}

pub const CASES: &[Case] = &[
    // ---------- 记忆检索 ----------
    Case {
        domain: "记忆检索",
        query: "记忆系统的语义召回",
        related: "向量检索可以提升语义匹配的准确率",
        unrelated: "记忆宫殿是一种古老的记忆术",
    },
    Case {
        domain: "记忆检索",
        query: "球的嵌入向量",
        related: "每个记忆节点保存一个高维语义表示",
        unrelated: "管道连接两个球并带有权重",
    },
    Case {
        domain: "记忆检索",
        query: "注入时的 token 预算",
        related: "按上下文窗口大小裁剪召回内容",
        unrelated: "水的流动遵循阻力最小路径",
    },
    Case {
        domain: "记忆检索",
        query: "合并两个语义相同的球",
        related: "余弦相似度超过阈值时归并节点",
        unrelated: "分裂一个内容过于杂乱的球",
    },
    Case {
        domain: "记忆检索",
        query: "冷存储淘汰策略",
        related: "内容列表超限时把最不常用的条目移到外部",
        unrelated: "显著性决定注入时的水量",
    },
    Case {
        domain: "记忆检索",
        query: "多向量 MaxSim 打分",
        related: "每个查询 token 找最相似的内容 token",
        unrelated: "单向量用余弦比较整体语义",
    },
    Case {
        domain: "记忆检索",
        query: "时间衰减",
        related: "记忆强度随时间指数下降",
        unrelated: "访问会补充水量强化记忆",
    },
    Case {
        domain: "记忆检索",
        query: "跨会话预热",
        related: "新对话开始时加载上次的话题",
        unrelated: "归档的球仍然参与检索",
    },
    // ---------- 编程 ----------
    Case {
        domain: "编程",
        query: "Rust 所有权转移",
        related: "值被移动后原变量不可再用",
        unrelated: "生命周期标注用于借用检查",
    },
    Case {
        domain: "编程",
        query: "async 运行时",
        related: "Tokio 提供异步任务调度",
        unrelated: "panic 会展开栈并终止线程",
    },
    Case {
        domain: "编程",
        query: "错误处理",
        related: "用 Result 传播可恢复错误",
        unrelated: "泛型让代码复用而无需运行时开销",
    },
    Case {
        domain: "编程",
        query: "闭包捕获",
        related: "匿名函数可以借用或移动外部变量",
        unrelated: "trait 对象支持动态分发",
    },
    Case {
        domain: "编程",
        query: "数据库索引",
        related: "B+ 树加速范围查询",
        unrelated: "事务保证 ACID 特性",
    },
    Case {
        domain: "编程",
        query: "缓存穿透",
        related: "查询不存在的键导致请求打到数据库",
        unrelated: "缓存雪崩是大量键同时过期",
    },
    Case {
        domain: "编程",
        query: "负载均衡",
        related: "把请求分发到多个后端实例",
        unrelated: "限流保护系统不被压垮",
    },
    Case {
        domain: "编程",
        query: "消息队列",
        related: "异步解耦生产者与消费者",
        unrelated: "分布式锁保证互斥访问",
    },
    // ---------- 中医典籍 ----------
    Case {
        domain: "中医",
        query: "伤寒论的表证",
        related: "太阳病脉浮头项强痛而恶寒",
        unrelated: "麻黄汤发汗解表",
    },
    Case {
        domain: "中医",
        query: "本草纲目的分类",
        related: "按水火土金石草木分类药物",
        unrelated: "四气五味是药性理论",
    },
    Case {
        domain: "中医",
        query: "黄帝内经的养生",
        related: "法于阴阳和于术数食饮有节",
        unrelated: "望闻问切是诊断方法",
    },
    Case {
        domain: "中医",
        query: "神农本草经的上品",
        related: "无毒可久服轻身延年的药物",
        unrelated: "十八反是配伍禁忌",
    },
    Case {
        domain: "中医",
        query: "温病与伤寒的区别",
        related: "温病从口鼻而入传变快",
        unrelated: "六经辨证是伤寒的框架",
    },
    Case {
        domain: "中医",
        query: "方剂君臣佐使",
        related: "主药辅药佐药使药的配伍原则",
        unrelated: "煎药需要先武火后文火",
    },
    // ---------- 日常 ----------
    Case {
        domain: "日常",
        query: "怎么做红烧肉",
        related: "五花肉焯水后加冰糖老抽慢炖",
        unrelated: "清蒸鱼要水开后再上锅",
    },
    Case {
        domain: "日常",
        query: "地铁换乘",
        related: "在换乘站台走通道换另一条线路",
        unrelated: "公交车可以用手机扫码",
    },
    Case {
        domain: "日常",
        query: "感冒了怎么办",
        related: "多喝水休息必要时吃退烧药",
        unrelated: "牙疼需要看牙医",
    },
    Case {
        domain: "日常",
        query: "租房注意事项",
        related: "签合同前检查水电和押金条款",
        unrelated: "买房要看产权年限",
    },
    Case {
        domain: "日常",
        query: "手机电池保养",
        related: "避免长期满电和高温环境",
        unrelated: "屏幕贴膜防刮花",
    },
    Case {
        domain: "日常",
        query: "跑步膝盖疼",
        related: "可能是跑姿不对或跑量过大",
        unrelated: "游泳对关节压力小",
    },
    // ---------- 抽象 ----------
    Case {
        domain: "抽象",
        query: "如何提高专注力",
        related: "减少干扰并把任务拆小",
        unrelated: "睡眠不足影响记忆力",
    },
    Case {
        domain: "抽象",
        query: "团队沟通效率",
        related: "明确责任分工减少信息中转",
        unrelated: "会议纪要要当天发出",
    },
    Case {
        domain: "抽象",
        query: "学习新技能的方法",
        related: "刻意练习加及时反馈",
        unrelated: "兴趣是最好的老师",
    },
    Case {
        domain: "抽象",
        query: "决策的沉没成本",
        related: "已投入的资源不应影响未来选择",
        unrelated: "机会成本是放弃的最大收益",
    },
    Case {
        domain: "抽象",
        query: "城市规划的步行友好",
        related: "缩窄车道拓宽人行道",
        unrelated: "地铁站点密度影响通勤",
    },
    Case {
        domain: "抽象",
        query: "音乐的调式",
        related: "大调明亮小调忧郁",
        unrelated: "节拍决定音乐的快慢",
    },
    // ---------- 难负例（同领域不同话题）----------
    Case {
        domain: "难负例",
        query: "向量数据库的 ANN 索引",
        related: "HNSW 用多层图加速近邻搜索",
        unrelated: "全文检索用倒排索引",
    },
    Case {
        domain: "难负例",
        query: "神经网络的注意力机制",
        related: "Query 和 Key 点积后 softmax 加权 Value",
        unrelated: "卷积核在图像上滑动提取特征",
    },
    Case {
        domain: "难负例",
        query: "编译器的中间表示",
        related: "LLVM IR 是平台无关的三地址码",
        unrelated: "词法分析把字符流切成 token",
    },
    Case {
        domain: "难负例",
        query: "分布式一致性",
        related: "Raft 通过选举和日志复制达成共识",
        unrelated: "分片把数据分散到多个节点",
    },
    Case {
        domain: "难负例",
        query: "操作系统的虚拟内存",
        related: "页表把虚拟地址映射到物理页",
        unrelated: "进程调度决定谁先运行",
    },
    Case {
        domain: "难负例",
        query: "HTTP 缓存控制",
        related: "Cache-Control 头指定过期时间",
        unrelated: "CDN 把静态资源分发到边缘",
    },
];
