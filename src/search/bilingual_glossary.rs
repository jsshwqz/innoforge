//! 中英双向工程/科研专业术语词表与覆盖度分析（Retrieval 2.0）。
//! 上游调用者：`routes::search`、`pipeline::steps::search`、`search::relevance`。
//! 模块禁区：严禁以「命中 1~2 个短词」冒充全文已覆盖而短路 LLM 专业扩写；仅当无残留未覆盖实词时才跳过 LLM。

/// 跨学科高频中英术语对照表（覆盖机械热管理、医工/骨科/生物医药、新能源/电化学/材料、电控/功率电子/PLC、AI/算法/光电传感、化工/环保/制造）。
pub const BILINGUAL_GLOSSARY: &[(&str, &str)] = &[
    // ── 1. 机械、热管理、流体与结构 ──
    ("双面水冷", "double-sided liquid cooling"),
    ("双面散热", "double-sided cooling"),
    ("双面冷却", "double-sided cooling"),
    ("微通道散热器", "microchannel heat sink"),
    ("微通道冷板", "microchannel cold plate"),
    ("微通道", "microchannel"),
    ("液冷板", "liquid cooling plate"),
    ("液冷系统", "liquid cooling system"),
    ("液冷", "liquid cooling"),
    ("水冷", "water cooling"),
    ("浸没式液冷", "immersion cooling"),
    ("相变散热", "phase change cooling"),
    ("相变材料", "phase change material"),
    ("风冷", "air cooling"),
    ("散热器", "heat sink"),
    ("散热片", "cooling fin"),
    ("散热", "thermal dissipation"),
    ("热管理", "thermal management"),
    ("均温板", "vapor chamber"),
    ("均热板", "vapor chamber"),
    ("热管", "heat pipe"),
    ("脉动热管", "pulsating heat pipe"),
    ("环路热管", "loop heat pipe"),
    ("液态金属", "liquid metal"),
    ("导热硅脂", "thermal grease"),
    ("导热垫", "thermal pad"),
    ("热界面材料", "thermal interface material"),
    ("换热器", "heat exchanger"),
    ("冷凝器", "condenser"),
    ("蒸发器", "evaporator"),
    ("制冷剂", "refrigerant"),
    ("冷却液", "coolant"),
    ("导热系数", "thermal conductivity"),
    ("热阻", "thermal resistance"),
    ("流道", "flow channel"),
    ("拓扑优化", "topology optimization"),
    ("减振器", "shock absorber"),
    ("隔振", "vibration isolation"),
    ("阻尼", "damping"),
    ("齿轮箱", "gearbox"),
    ("行星齿轮", "planetary gear"),
    ("谐波减速器", "harmonic drive"),
    ("RV减速器", "RV reducer"),
    ("滚珠丝杠", "ball screw"),
    ("直线导轨", "linear guide"),
    ("轴承", "bearing"),
    ("空气轴承", "air bearing"),
    ("磁悬浮", "magnetic levitation"),
    ("密封圈", "seal ring"),
    ("机械密封", "mechanical seal"),
    ("液压缸", "hydraulic cylinder"),
    ("气动执行器", "pneumatic actuator"),
    ("离心泵", "centrifugal pump"),
    ("柱塞泵", "piston pump"),
    ("调节阀", "control valve"),
    ("比例阀", "proportional valve"),
    ("电磁阀", "solenoid valve"),
    ("止回阀", "check valve"),
    ("涡轮增压", "turbocharger"),
    ("叶轮", "impeller"),
    ("喷嘴", "nozzle"),
    ("雾化", "atomization"),
    ("超声雾化", "ultrasonic atomization"),
    ("激光焊接", "laser welding"),
    ("搅拌摩擦焊", "friction stir welding"),
    ("增材制造", "additive manufacturing"),
    ("选区激光熔化", "selective laser melting"),
    ("3D打印", "3D printing"),
    ("注塑成型", "injection molding"),
    ("压铸", "die casting"),
    ("数控机床", "CNC machine tool"),
    ("精密加工", "precision machining"),
    ("疲劳寿命", "fatigue life"),
    ("断裂韧性", "fracture toughness"),
    ("应力集中", "stress concentration"),
    ("有限元分析", "finite element analysis"),
    ("计算流体力学", "computational fluid dynamics"),
    ("折叠屏", "foldable display"),
    ("铰链", "hinge"),
    ("转轴", "hinge shaft"),
    ("防尘", "dustproof"),
    ("防水", "waterproof"),
    ("润滑油", "lubricating oil"),
    ("润滑", "lubrication"),
    ("油嘴", "grease nipple"),
    ("动车组", "high-speed train"),
    ("转向架", "bogie"),
    ("无人机", "unmanned aerial vehicle"),
    ("多旋翼", "multirotor"),
    ("机器人", "robot"),
    ("机械臂", "robotic arm"),
    ("协作机器人", "collaborative robot"),
    ("夹爪", "gripper"),
    ("灵巧手", "dexterous hand"),
    // ── 2. 医工交叉、骨科、医疗器械与生物医药 ──
    ("骨科植入物", "orthopedic implant"),
    ("骨科", "orthopedic"),
    ("植入物", "implant"),
    ("人工关节", "artificial joint"),
    ("人工髋关节", "hip prosthesis"),
    ("人工膝关节", "knee prosthesis"),
    ("椎间融合器", "interbody fusion cage"),
    ("骨水泥", "bone cement"),
    ("骨缺损", "bone defect"),
    ("骨整合", "osseointegration"),
    ("牙种植体", "dental implant"),
    ("抗菌涂层", "antibacterial coating"),
    ("抗菌", "antibacterial"),
    ("抑菌", "antimicrobial"),
    ("生物膜", "biofilm"),
    ("羟基磷灰石", "hydroxyapatite"),
    ("生物相容性", "biocompatibility"),
    ("可降解", "biodegradable"),
    ("聚乳酸", "polylactic acid"),
    ("壳聚糖", "chitosan"),
    ("海藻酸钠", "sodium alginate"),
    ("透明质酸", "hyaluronic acid"),
    ("胶原蛋白", "collagen"),
    ("水凝胶", "hydrogel"),
    ("组织工程", "tissue engineering"),
    ("多孔支架", "porous scaffold"),
    ("血管支架", "vascular stent"),
    ("支架", "scaffold"),
    ("导管", "catheter"),
    ("球囊", "balloon"),
    ("手术机器人", "surgical robot"),
    ("腹腔镜", "laparoscope"),
    ("内窥镜", "endoscope"),
    ("外骨骼", "exoskeleton"),
    ("康复机器人", "rehabilitation robot"),
    ("脑卒中", "stroke"),
    ("偏瘫", "hemiplegia"),
    ("假肢", "prosthesis"),
    ("肌电信号", "electromyography"),
    ("脑机接口", "brain-computer interface"),
    ("脑电", "electroencephalography"),
    ("心电", "electrocardiogram"),
    ("血氧", "blood oxygen"),
    ("血糖", "blood glucose"),
    ("呼吸机", "ventilator"),
    ("微压氧舱", "hyperbaric oxygen chamber"),
    ("血液透析", "hemodialysis"),
    ("体外膜肺", "ECMO"),
    ("磁共振", "magnetic resonance imaging"),
    ("超声成像", "ultrasound imaging"),
    ("荧光探针", "fluorescent probe"),
    ("微流控", "microfluidics"),
    ("器官芯片", "organ-on-a-chip"),
    ("免疫层析", "immunochromatography"),
    ("PCR", "polymerase chain reaction"),
    ("基因编辑", "gene editing"),
    ("CRISPR", "CRISPR"),
    ("单克隆抗体", "monoclonal antibody"),
    ("抗体药物", "antibody drug"),
    ("抗体", "antibody"),
    ("多肽", "peptide"),
    ("疫苗", "vaccine"),
    ("信使核糖核酸", "mRNA"),
    ("脂质纳米颗粒", "lipid nanoparticle"),
    ("纳米颗粒", "nanoparticle"),
    ("外泌体", "exosome"),
    ("靶向递送", "targeted drug delivery"),
    ("缓释", "sustained release"),
    ("控释", "controlled release"),
    ("载药", "drug-loaded"),
    ("药物筛选", "drug screening"),
    ("细胞培养", "cell culture"),
    ("干细胞", "stem cell"),
    ("类器官", "organoid"),
    ("肿瘤", "tumor"),
    ("癌症", "cancer"),
    ("免疫治疗", "immunotherapy"),
    ("放疗", "radiotherapy"),
    ("光动力", "photodynamic therapy"),
    ("光热治疗", "photothermal therapy"),
    ("创面敷料", "wound dressing"),
    ("止血", "hemostasis"),
    // ── 3. 材料、冶金、表面工程与新能源电池 ──
    ("钛合金", "titanium alloy"),
    ("纯钛", "pure titanium"),
    ("铝合金", "aluminum alloy"),
    ("镁合金", "magnesium alloy"),
    ("镍钛合金", "nitinol"),
    ("形状记忆合金", "shape memory alloy"),
    ("高温合金", "superalloy"),
    ("不锈钢", "stainless steel"),
    ("硬质合金", "cemented carbide"),
    ("高熵合金", "high-entropy alloy"),
    ("碳纤维", "carbon fiber"),
    ("玻璃纤维", "glass fiber"),
    ("芳纶", "aramid"),
    ("复合材料", "composite material"),
    ("陶瓷基", "ceramic matrix"),
    ("氧化铝", "alumina"),
    ("氧化锆", "zirconia"),
    ("氮化硅", "silicon nitride"),
    ("氮化铝", "aluminum nitride"),
    ("碳化硅", "silicon carbide"),
    ("氮化镓", "gallium nitride"),
    ("氧化锌", "zinc oxide"),
    ("二氧化钛", "titanium dioxide"),
    ("石墨烯", "graphene"),
    ("碳纳米管", "carbon nanotube"),
    ("量子点", "quantum dot"),
    ("金属有机框架", "metal-organic framework"),
    ("气凝胶", "aerogel"),
    ("超导", "superconductor"),
    ("压电材料", "piezoelectric material"),
    ("压电陶瓷", "piezoelectric ceramic"),
    ("铁电", "ferroelectric"),
    ("热电", "thermoelectric"),
    ("超材料", "metamaterial"),
    ("超表面", "metasurface"),
    ("表面改性", "surface modification"),
    ("表面处理", "surface treatment"),
    ("阳极氧化", "anodizing"),
    ("微弧氧化", "micro-arc oxidation"),
    ("物理气相沉积", "physical vapor deposition"),
    ("化学气相沉积", "chemical vapor deposition"),
    ("原子层沉积", "atomic layer deposition"),
    ("热喷涂", "thermal spraying"),
    ("冷喷涂", "cold spraying"),
    ("等离子喷涂", "plasma spraying"),
    ("电镀", "electroplating"),
    ("防腐涂层", "anticorrosion coating"),
    ("耐磨涂层", "wear-resistant coating"),
    ("疏水涂层", "hydrophobic coating"),
    ("亲水涂层", "hydrophilic coating"),
    ("涂层", "coating"),
    ("镀层", "plating"),
    ("薄膜", "thin film"),
    ("光刻胶", "photoresist"),
    ("封装材料", "packaging material"),
    ("固态电解质", "solid-state electrolyte"),
    ("硫化物电解质", "sulfide electrolyte"),
    ("氧化物电解质", "oxide electrolyte"),
    ("聚合物电解质", "polymer electrolyte"),
    ("固态电池", "solid-state battery"),
    ("半固态电池", "semi-solid-state battery"),
    ("硫化物", "sulfide"),
    ("电解质", "electrolyte"),
    ("锂离子电池", "lithium-ion battery"),
    ("锂电池", "lithium battery"),
    ("钠离子电池", "sodium-ion battery"),
    ("锂金属", "lithium metal"),
    ("硅碳负极", "silicon-carbon anode"),
    ("正极材料", "cathode material"),
    ("负极材料", "anode material"),
    ("三元材料", "NMC cathode"),
    ("磷酸铁锂", "lithium iron phosphate"),
    ("隔膜", "separator"),
    ("电解液", "liquid electrolyte"),
    ("极片", "electrode"),
    ("集流体", "current collector"),
    ("热失控", "thermal runaway"),
    ("枝晶", "dendrite"),
    ("界面", "interface"),
    ("储能", "energy storage"),
    ("超级电容器", "supercapacitor"),
    ("液流电池", "flow battery"),
    ("燃料电池", "fuel cell"),
    ("质子交换膜", "proton exchange membrane"),
    ("双极板", "bipolar plate"),
    ("电解水制氢", "water electrolysis hydrogen"),
    ("制氢", "hydrogen production"),
    ("储氢", "hydrogen storage"),
    ("钙钛矿", "perovskite"),
    ("光伏", "photovoltaic"),
    ("太阳能电池", "solar cell"),
    ("风电", "wind power"),
    ("电池健康状态", "battery state of health"),
    ("电池管理", "battery management system"),
    // ── 4. 电气、功率电子、电机与工业控制 ──
    ("功率模块", "power module"),
    ("逆变器", "inverter"),
    ("整流器", "rectifier"),
    ("变流器", "power converter"),
    ("开关电源", "switching power supply"),
    ("母排", "busbar"),
    ("叠层母排", "laminated busbar"),
    ("IGBT", "IGBT"),
    ("MOSFET", "MOSFET"),
    ("场效应管", "field-effect transistor"),
    ("二极管", "diode"),
    ("电驱", "electric drive"),
    ("电机驱动", "motor drive"),
    ("电机", "electric motor"),
    ("永磁同步电机", "permanent magnet synchronous motor"),
    ("永磁同步", "permanent magnet synchronous"),
    ("异步电机", "induction motor"),
    ("无刷电机", "brushless DC motor"),
    ("开关磁阻", "switched reluctance motor"),
    ("步进电机", "stepper motor"),
    ("伺服电机", "servo motor"),
    ("定子", "stator"),
    ("转子", "rotor"),
    ("绕组", "winding"),
    ("磁钢", "permanent magnet"),
    ("扁线电机", "hairpin motor"),
    ("轴向磁通", "axial flux"),
    ("无线充电", "wireless power transfer"),
    ("谐振", "resonance"),
    ("电磁屏蔽", "electromagnetic shielding"),
    ("电磁兼容", "electromagnetic compatibility"),
    ("变压器", "transformer"),
    ("电感器", "inductor"),
    ("电容器", "capacitor"),
    ("断路器", "circuit breaker"),
    ("继电器", "relay"),
    ("接触器", "contactor"),
    ("防雷", "surge protection"),
    ("接地", "grounding"),
    ("微电网", "microgrid"),
    ("充电桩", "EV charger"),
    ("直流快充", "DC fast charging"),
    ("模型预测控制", "model predictive control"),
    ("滑模控制", "sliding mode control"),
    ("自适应控制", "adaptive control"),
    ("模糊控制", "fuzzy control"),
    ("PID控制", "PID control"),
    ("可编程控制器", "PLC"),
    ("现场总线", "fieldbus"),
    ("数字孪生", "digital twin"),
    ("故障诊断", "fault diagnosis"),
    ("预测性维护", "predictive maintenance"),
    ("状态监测", "condition monitoring"),
    ("测温", "temperature monitoring"),
    ("温度传感器", "temperature sensor"),
    ("压力传感器", "pressure sensor"),
    ("力传感器", "force sensor"),
    ("位移传感器", "displacement sensor"),
    ("陀螺仪", "gyroscope"),
    ("加速度计", "accelerometer"),
    ("惯性导航", "inertial navigation"),
    ("传感器", "sensor"),
    // ── 5. 计算机、AI、通信、光电与半导体 ──
    ("半导体封装", "semiconductor packaging"),
    ("先进封装", "advanced packaging"),
    ("晶圆", "wafer"),
    ("半导体", "semiconductor"),
    ("光刻机", "lithography"),
    ("刻蚀", "etching"),
    ("离子注入", "ion implantation"),
    ("化学机械抛光", "chemical mechanical polishing"),
    ("芯片", "integrated circuit"),
    ("射频", "radio frequency"),
    ("天线阵列", "antenna array"),
    ("波束赋形", "beamforming"),
    ("毫米波雷达", "millimeter-wave radar"),
    ("激光雷达", "LiDAR"),
    ("太赫兹", "terahertz"),
    ("光纤传感", "optical fiber sensing"),
    ("光纤通信", "optical fiber communication"),
    ("光波导", "optical waveguide"),
    ("硅光", "silicon photonics"),
    ("激光器", "laser"),
    ("飞秒激光", "femtosecond laser"),
    ("激光", "laser"),
    ("全息", "holography"),
    ("微透镜", "microlens"),
    ("偏振", "polarization"),
    ("图像传感器", "image sensor"),
    ("强化学习", "reinforcement learning"),
    ("深度学习", "deep learning"),
    ("神经网络", "neural network"),
    ("图神经网络", "graph neural network"),
    ("注意力机制", "attention mechanism"),
    ("扩散模型", "diffusion model"),
    ("联邦学习", "federated learning"),
    ("迁移学习", "transfer learning"),
    ("知识蒸馏", "knowledge distillation"),
    ("大语言模型", "large language model"),
    ("检索增强生成", "retrieval augmented generation"),
    ("语义分割", "semantic segmentation"),
    ("目标检测", "object detection"),
    ("异常检测", "anomaly detection"),
    ("点云", "point cloud"),
    ("三维重建", "3D reconstruction"),
    ("立体视觉", "stereo vision"),
    ("路径规划", "path planning"),
    ("自主导航", "autonomous navigation"),
    ("自动驾驶", "autonomous driving"),
    ("边缘计算", "edge computing"),
    ("区块链", "blockchain"),
    ("同态加密", "homomorphic encryption"),
    ("量子计算", "quantum computing"),
    ("量子通信", "quantum communication"),
    // ── 6. 化工、环保与分离催化 ──
    ("催化剂", "catalyst"),
    ("电催化", "electrocatalysis"),
    ("光催化", "photocatalysis"),
    ("分子筛", "molecular sieve"),
    ("沸石", "zeolite"),
    ("活性炭", "activated carbon"),
    ("膜分离", "membrane separation"),
    ("反渗透", "reverse osmosis"),
    ("纳滤", "nanofiltration"),
    ("超滤", "ultrafiltration"),
    ("离子交换", "ion exchange"),
    ("精馏", "distillation"),
    ("萃取", "extraction"),
    ("吸附", "adsorption"),
    ("碳捕集", "carbon capture"),
    ("二氧化碳还原", "CO2 reduction"),
    ("废水处理", "wastewater treatment"),
    ("脱硫", "desulfurization"),
    ("脱硝", "denitrification"),
    ("有机废气", "volatile organic compounds"),
    ("阻燃", "flame retardant"),
    ("增韧", "toughening"),
    ("交联", "crosslinking"),
    ("聚合", "polymerization"),
    ("乳化", "emulsification"),
    ("微胶囊", "microcapsule"),
    ("陶瓷膜", "ceramic membrane"),
    ("回收利用", "recycling"),
    ("生物质", "biomass"),
];

const CJK_STOPWORDS: &[&str] = &[
    "一种", "用于", "基于", "具有", "实现", "以及", "及其", "或者", "并且", "通过", "采用", "针对",
    "涉及", "相关", "新型", "高效", "智能", "自动", "方法", "装置", "系统", "结构", "设备", "组件",
    "模块", "技术", "工艺", "制造", "制备", "设计", "应用", "表面", "内部", "外部", "多层", "复合",
    "的", "和", "与", "及", "在", "对", "为", "中", "之", "型", "性", "化",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlossaryExpansion {
    pub matched_zh: Vec<String>,
    pub en_terms: Vec<String>,
    pub uncovered_cjk: Vec<String>,
    pub is_fully_covered: bool,
}

impl GlossaryExpansion {
    pub fn joined_en(&self) -> Option<String> {
        if self.en_terms.is_empty() {
            None
        } else {
            Some(self.en_terms.join(" "))
        }
    }
}

fn sorted_glossary_by_zh_len() -> Vec<(&'static str, &'static str)> {
    let mut items: Vec<(&'static str, &'static str)> = BILINGUAL_GLOSSARY.to_vec();
    items.sort_by_key(|a| std::cmp::Reverse(a.0.chars().count()));
    items
}

/// 分析中文查询的专业术语覆盖度：
/// - 最长优先匹配，避免子词重复污染；
/// - 剥离匹配术语与专利套话停用词后，若仍残留 >=2 个连续汉字实词，`is_fully_covered = false`，
///   强制上层调用 LLM `FastRewrite` 通道翻译未覆盖词，严禁短路丢词！
pub fn expand_zh_to_en_coverage(query: &str) -> GlossaryExpansion {
    let trimmed = query.trim();
    let mut matched_zh: Vec<String> = Vec::new();
    let mut en_terms: Vec<String> = Vec::new();
    let mut remaining = trimmed.to_string();

    for (zh, en) in sorted_glossary_by_zh_len() {
        if remaining.contains(zh) {
            matched_zh.push(zh.to_string());
            let en_s = en.to_string();
            if !en_terms.iter().any(|t| t.eq_ignore_ascii_case(&en_s)) {
                en_terms.push(en_s);
            }
            remaining = remaining.replace(zh, " ");
        }
    }

    for stop in CJK_STOPWORDS {
        remaining = remaining.replace(stop, " ");
    }

    let mut uncovered_cjk: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in remaining.chars() {
        if ('\u{4E00}'..='\u{9FFF}').contains(&ch) {
            cur.push(ch);
        } else if !cur.is_empty() {
            if cur.chars().count() >= 2 {
                uncovered_cjk.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
    }
    if cur.chars().count() >= 2 {
        uncovered_cjk.push(cur);
    }

    let is_fully_covered = !en_terms.is_empty() && uncovered_cjk.is_empty();
    GlossaryExpansion {
        matched_zh,
        en_terms,
        uncovered_cjk,
        is_fully_covered,
    }
}

/// 反向 `EN -> ZH` 确定性术语扩写：供英文查询召回本地中文专利库。
pub fn expand_en_to_zh_terms(query: &str) -> Vec<String> {
    let lower = query.to_ascii_lowercase();
    let mut items: Vec<(&'static str, &'static str)> = BILINGUAL_GLOSSARY.to_vec();
    items.sort_by_key(|a| std::cmp::Reverse(a.1.len()));

    let mut masked = lower;
    let mut zh_terms: Vec<String> = Vec::new();
    for (zh, en) in items {
        let en_l = en.to_ascii_lowercase();
        if en_l.len() < 3 {
            continue;
        }
        if contains_ascii_phrase(&masked, &en_l) {
            let zh_s = zh.to_string();
            if !zh_terms.contains(&zh_s) {
                zh_terms.push(zh_s);
            }
            masked = masked.replace(&en_l, " ");
            if zh_terms.len() >= 8 {
                break;
            }
        }
    }
    zh_terms
}

fn contains_ascii_phrase(haystack: &str, phrase: &str) -> bool {
    let mut start = 0usize;
    while let Some(rel) = haystack.get(start..).and_then(|s| s.find(phrase)) {
        let idx = start + rel;
        let end = idx + phrase.len();
        let prev_ok = idx == 0
            || !haystack
                .get(..idx)
                .and_then(|s| s.chars().next_back())
                .is_some_and(|c| c.is_ascii_alphanumeric());
        let next_ok = end >= haystack.len()
            || !haystack
                .get(end..)
                .and_then(|s| s.chars().next())
                .is_some_and(|c| c.is_ascii_alphanumeric());
        if prev_ok && next_ok {
            return true;
        }
        start = idx + phrase.len().max(1);
    }
    false
}

/// 合并锚点术语与 AI 返回英文扩写词（保锚点优先、去重、最多 12 个词项）。
pub fn merge_anchor_and_ai_terms(anchors: &[String], ai_raw: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut seen_words: std::collections::HashSet<String> = std::collections::HashSet::new();

    for a in anchors {
        let clean = a.trim();
        if !clean.is_empty() && seen_words.insert(clean.to_ascii_lowercase()) {
            out.push(clean.to_string());
        }
    }

    let cleaned_ai: String = ai_raw
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches(|c: char| c == '"' || c == '\'' || c == '`')
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || c.is_ascii_whitespace() || *c == '-')
        .collect();

    for word in cleaned_ai.split_whitespace() {
        let low = word.to_ascii_lowercase();
        let already_in_anchor = out.iter().any(|phrase| {
            phrase
                .to_ascii_lowercase()
                .split_whitespace()
                .any(|w| w == low)
        });
        if !already_in_anchor && seen_words.insert(low) {
            out.push(word.to_string());
            if out.len() >= 12 {
                break;
            }
        }
    }

    out.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glossary_has_at_least_300_pairs() {
        assert!(
            BILINGUAL_GLOSSARY.len() >= 300,
            "期望至少 300 组双语专业术语，实际 {}",
            BILINGUAL_GLOSSARY.len()
        );
    }

    #[test]
    fn orthopedic_cooling_query_keeps_all_domain_terms() {
        let exp = expand_zh_to_en_coverage("双面水冷钛合金骨科植入物表面抗菌涂层");
        let joined = exp.joined_en().expect("must expand");
        assert!(joined.contains("double-sided liquid cooling"), "{joined}");
        assert!(joined.contains("titanium alloy"), "{joined}");
        assert!(joined.contains("orthopedic implant"), "{joined}");
        assert!(joined.contains("antibacterial coating"), "{joined}");
        assert!(exp.is_fully_covered, "uncovered={:?}", exp.uncovered_cjk);
    }

    #[test]
    fn uncovered_technical_terms_prevent_ai_short_circuit() {
        let exp = expand_zh_to_en_coverage("双面水冷钛合金骨科植入物超疏冰仿生微纳纹");
        assert!(
            !exp.is_fully_covered,
            "含未覆盖专业词时绝不可标记 is_fully_covered=true 短路 AI 扩写"
        );
        assert!(
            exp.uncovered_cjk.iter().any(|w| w.contains("超疏冰")),
            "未覆盖词应被精准识别: {:?}",
            exp.uncovered_cjk
        );
    }

    #[test]
    fn reverse_en_to_zh_hits_chinese_patent_terms() {
        let zh = expand_en_to_zh_terms("solid-state battery sulfide electrolyte");
        assert!(zh.contains(&"固态电池".to_string()), "{zh:?}");
        assert!(zh.contains(&"硫化物电解质".to_string()), "{zh:?}");
        assert!(
            !zh.contains(&"硫化物".to_string()) && !zh.contains(&"电解质".to_string()),
            "最长优先掩蔽应避免复合词被重复拆成碎片: {zh:?}"
        );
        let single = expand_en_to_zh_terms("sulfide cathode");
        assert!(single.contains(&"硫化物".to_string()), "{single:?}");
    }

    #[test]
    fn merge_anchor_and_ai_terms_preserves_anchors_without_duplication() {
        let anchors = vec![
            "double-sided liquid cooling".to_string(),
            "titanium alloy".to_string(),
        ];
        let merged = merge_anchor_and_ai_terms(
            &anchors,
            "titanium superhydrophobic bioinspired cooling texture",
        );
        assert!(merged.contains("double-sided liquid cooling"), "{merged}");
        assert!(merged.contains("titanium alloy"), "{merged}");
        assert!(merged.contains("superhydrophobic"), "{merged}");
        assert!(merged.contains("bioinspired"), "{merged}");
        assert!(merged.contains("texture"), "{merged}");
    }
}
