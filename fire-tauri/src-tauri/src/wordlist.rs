/// 臉臭茶餐廳冷錢包 — 粵語助記詞表
/// 256 個正宗港式粵語詞，只有港人/粵語人先識
/// 每個 byte (0-255) 對應一個詞，組合起來就係你嘅錢包地址
/// 地址格式：「凍檸茶·走冰·菠蘿油·加底·叉燒·埋單」

pub const CANTWORDS: [&str; 256] = [
    // 0-31: 飲品
    "奶茶", "檸茶", "鴛鴦", "齋啡", "檸水", "阿華田", "好立克", "利賓納",
    "菊花茶", "杏仁霜", "凍檸", "檸樂", "檸蜜", "柑汁", "荳漿", "紅豆冰",
    "菠蘿冰", "忌廉", "茶走", "熱朱", "薑汁", "可樂", "汽水", "啤酒",
    "蒸餾水", "椰汁", "涼茶", "雞骨草", "廿四味", "酸梅湯", "竹蔗水", "火麻仁",
    // 32-63: 主食
    "菠蘿油", "西多士", "公仔麵", "通粉", "意粉", "出前丁", "腸仔", "餐肉",
    "煎蛋", "太陽蛋", "火腿", "沙嗲牛", "叉燒", "燒鵝", "燒肉", "白切雞",
    "油雞", "鹹魚", "梅菜", "牛河", "牛腩", "豬扒", "雞扒", "魚蛋",
    "燒賣", "腸粉", "蝦餃", "叉燒包", "蛋撻", "老婆餅", "雞尾包", "排包",
    // 64-95: 更多食物
    "方包", "油條", "皮蛋", "鹹蛋", "茶葉蛋", "瀨粉", "河粉", "米粉",
    "伊麵", "碟頭飯", "焗飯", "炒飯", "白粥", "油菜", "芥蘭", "菜心",
    "豆腐", "雲吞", "豬腸粉", "蘿蔔糕", "馬拉糕", "鳳爪", "排骨", "春卷",
    "咖喱", "沙爹", "蠔油", "豉油", "辣醬", "芝麻", "花生", "腐乳",
    // 96-127: 茶餐廳動作
    "走冰", "少甜", "飛砂", "走奶", "加底", "炒底", "轉蛋", "走青",
    "加辣", "走汁", "走油", "多醬", "少辣", "打包", "堂食", "外賣",
    "加料", "淨食", "加蛋", "雙拼", "配湯", "加大", "細碗", "大碗",
    "例牌", "多冰", "少冰", "特濃", "淡啲", "濃啲", "半熟", "全熟",
    // 128-159: 場景
    "埋單", "搞掂", "等陣", "做乜", "落單", "加單", "轉枱", "坐低",
    "企位", "卡位", "收銀", "廚房", "水吧", "夥計", "老細", "收皮",
    "行開", "快啲", "唔該", "多謝", "冇嘢", "有冇", "幾多", "算啦",
    "知道", "明白", "得啦", "好嘞", "唔好", "罰企", "抹枱", "執枱",
    // 160-191: 俚語
    "吹水", "扮嘢", "痴線", "論盡", "甩底", "走佬", "撞鬼", "發夢",
    "蝦碌", "發瘟", "傻佬", "八婆", "叻仔", "古惑", "拍拖", "搏命",
    "博懵", "執笠", "標青", "醒目", "精明", "抵死", "陰功", "嘥氣",
    "掟煲", "收兵", "屈機", "標參", "爆鑊", "甩轆", "柴台", "彈弓",
    // 192-223: 地名/交通
    "天星", "叮叮", "紅Van", "綠Van", "巴士", "的士", "地鐵", "山頂",
    "維港", "油麻地", "旺角", "深水埗", "銅鑼灣", "中環", "尖沙咀", "西環",
    "北角", "筲箕灣", "柴灣", "赤柱", "大坑", "元朗", "荃灣", "屯門",
    "沙田", "大埔", "粉嶺", "上水", "黃大仙", "觀塘", "將軍澳", "西貢",
    // 224-255: 雜項
    "麻雀", "六合彩", "馬場", "跑馬", "利是", "揮春", "年糕", "月餅",
    "湯圓", "糭", "盆菜", "打邊爐", "雞煲", "煲仔飯", "糖水", "芝麻糊",
    "豆腐花", "雞蛋仔", "格仔餅", "魚蛋檔", "車仔麵", "大排檔", "冰室", "茶記",
    "街市", "士多", "辦館", "涼茶舖", "燒臘舖", "粥麵舖", "糧油舖", "押",
];

pub fn cantwords_to_address(bytes: &[u8], count: usize) -> String {
    let words: Vec<&str> = bytes.iter().take(count).map(|b| CANTWORDS[*b as usize]).collect();
    words.join("·")
}

pub fn cantwords_to_full(bytes: &[u8]) -> String {
    let words: Vec<&str> = bytes.iter().map(|b| CANTWORDS[*b as usize]).collect();
    words.join(" ")
}

pub const BOSS_GREETINGS: [&str; 8] = [
    "做乜啊？快啲落單啦",
    "又嚟搞我？講啦要咩",
    "企喺度做乜？坐低啦",
    "睇咩睇啊？落單未啊",
    "吓？你又嚟？算啦坐低",
    "行開行開…算啦入嚟啦",
    "今日唔想做…但係你嚟咗",
    "臉臭唔代表唔招呼你",
];

pub const BOSS_WALLET_CREATED: [&str; 4] = [
    "呢個係你嘅地址，記住唔好冚家都話俾人知",
    "搞掂啦！地址喺度，唔見咗唔關我事",
    "得咗！呢串嘢就係你嘅身份，收好佢",
    "整好啦，以後呢度就係你嘅枱號",
];

pub const BOSS_BALANCE: [&str; 4] = [
    "數都唔識數？你有咁多啦",
    "成日問錢…你有呢啲啦收皮",
    "又數銀紙？你個戶口得咁多",
    "唔使成日睇住個錢包啦",
];

pub const BOSS_TRANSFER: [&str; 4] = [
    "咁大手筆？轉咗啦收皮",
    "轉帳？好啦搞掂唔好煩我",
    "錢轉走咗，後悔都冇用",
    "搞掂，你個荷包輕咗啲喇",
];

pub const BOSS_NO_MONEY: [&str; 4] = [
    "冇錢就唔好扮大方啦",
    "窮撚仲想轉帳？返去搵錢先啦",
    "戶口得返咁少你仲想點？",
    "唔夠錢喎…不如去打多份工",
];

pub fn boss_says(lines: &[&'static str]) -> &'static str {
    let idx = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as usize) % lines.len();
    lines[idx]
}

// === 倉頡字根地址系統 ===
// 用戶揀字 → 拆倉頡字根 → 用密鑰打亂 → 變成專屬地址
// 例：啦+度 → 口手手+戈大 → 打亂 → 大口·手戈·手

pub const CANGJIE_RADICALS: &[char] = &[
    '日', '月', '金', '木', '水', '火', '土', '竹',
    '戈', '十', '大', '中', '一', '弓', '人', '心',
    '手', '口', '尸', '廿', '山', '女', '田', '卜',
];

pub const CANT_CANGJIE: &[(&str, &str)] = &[
    // 語氣詞
    ("啦", "口手手"), ("囉", "口月中"), ("咩", "口廿十"), ("喎", "口月土"),
    ("嘅", "口人大"), ("㗎", "口木口"), ("嘛", "口戈金"), ("噃", "口竹十"),
    ("咪", "口弓木"), ("啊", "口一口"), ("呀", "口一女"), ("喂", "口月女"),
    ("嗰", "口人口"), ("噉", "口廿一"), ("嘢", "口卜中"), ("咁", "口廿一"),
    // 常用動詞
    ("食", "人戈口"), ("飲", "人弓人"), ("行", "竹人一"), ("企", "人一"),
    ("坐", "人人土"), ("瞓", "月山竹"), ("玩", "一戈弓"), ("買", "田金"),
    ("賣", "土金山"), ("開", "日弓"), ("關", "日廿手"), ("揸", "手日木"),
    ("攞", "手月口"), ("擺", "手月田"), ("整", "木月大"), ("煮", "火十口"),
    // 形容詞
    ("靚", "月手月"), ("正", "一卜一"), ("勁", "大口月"), ("型", "一戈竹"),
    ("廢", "戈廿山"), ("衰", "卜口女"), ("醒", "一田日"), ("蠢", "日山中"),
    ("肥", "月弓人"), ("瘦", "大竹戈"), ("高", "卜口月"), ("矮", "口女木"),
    ("快", "心大"), ("慢", "心廿田"), ("平", "一火十"), ("貴", "一金山"),
    // 名詞
    ("錢", "金戈手"), ("人", "人"), ("仔", "人十"), ("女", "女"),
    ("佬", "人十大"), ("婆", "女水"), ("鬼", "竹戈"), ("水", "水"),
    ("火", "火"), ("風", "竹弓口"), ("雨", "一月中"), ("雷", "一月田"),
    ("月", "月"), ("日", "日"), ("星", "日竹一"), ("光", "火山"),
    // 食物
    ("茶", "廿人木"), ("奶", "女弓"), ("粥", "弓木戈"), ("飯", "人木戈"),
    ("麵", "一田一"), ("粉", "弓木金"), ("蛋", "弓日一"), ("肉", "人月人"),
    ("魚", "弓火"), ("雞", "竹日人"), ("鵝", "弓戈竹"), ("豬", "一口竹"),
    ("牛", "竹手"), ("蝦", "中戈口"), ("蟹", "中日弓"), ("菜", "廿木"),
    // 數字
    ("一", "一"), ("二", "一一"), ("三", "一一一"), ("四", "金月"),
    ("五", "一木一"), ("六", "卜金"), ("七", "十山"), ("八", "竹人"),
    ("九", "大弓"), ("十", "十"), ("百", "一日"), ("千", "竹十"),
    // 地方
    ("街", "竹口一"), ("巷", "竹金弓"), ("樓", "木中女"), ("舖", "戈口"),
    ("橋", "木竹金"), ("灣", "水弓月"), ("角", "弓月手"), ("塘", "土口月"),
    ("山", "山"), ("海", "水人月"), ("島", "竹日山"), ("嶺", "山人一"),
    // 俚語
    ("痴", "大口心"), ("癲", "大月山"), ("傻", "人口竹"), ("懵", "心月竹"),
    ("屈", "尸山"), ("掟", "手月一"), ("劈", "金十竹"), ("索", "十金弓"),
    ("潮", "水十月"), ("毒", "手月戈"), ("伏", "人大"), ("醜", "金田金"),
];

pub fn scramble_radicals(radicals: &[char], key: &[u8]) -> Vec<char> {
    if radicals.is_empty() { return vec![]; }
    let mut result = radicals.to_vec();
    let len = result.len();
    for i in (1..len).rev() {
        let ki = key[i % key.len()] as usize;
        let j = ki % (i + 1);
        result.swap(i, j);
    }
    result
}

pub const BOSS_ADDRESS_CREATED: [&str; 4] = [
    "咁正式，都要落工啦，細路仔",
    "搞咩啊整地址…好啦好啦記住佢",
    "得啦得啦，呢個就係你嘅招牌",
    "唓，又一個來攪嘢嘅…地址喺度",
];

pub const PICK_SUGGESTIONS: [&str; 32] = [
    "啦", "度", "嘢", "咩", "靚", "正", "勁", "型",
    "食", "飲", "茶", "奶", "街", "角", "灣", "塘",
    "火", "風", "月", "星", "痴", "癲", "傻", "懵",
    "錢", "人", "仔", "女", "快", "慢", "高", "肥",
];

// === 英文 → 粵語諧音表 ===
// 港人中英夾雜："你尼個STRAWBERRY食唔食啦"
// STRAWBERRY → 士多啤梨 → 倉頡拆字 → 地址

pub const ENG_TO_CANT: &[(&str, &str)] = &[
    // 生果
    ("strawberry", "士多啤梨"), ("cherry", "車厘子"), ("lemon", "檸檬"),
    ("mango", "芒果"), ("orange", "橙"), ("apple", "蘋果"),
    // 食物
    ("chocolate", "朱古力"), ("cheese", "芝士"), ("toast", "多士"),
    ("cream", "忌廉"), ("salad", "沙律"), ("sandwich", "三文治"),
    ("cookie", "曲奇"), ("pudding", "布甸"), ("toffee", "拖肥"),
    ("waffle", "窩夫"), ("pie", "批"), ("curry", "咖喱"),
    ("soda", "梳打"), ("coffee", "咖啡"),
    // 飲品
    ("beer", "啤酒"), ("whisky", "威士忌"), ("brandy", "白蘭地"),
    ("gin", "氈酒"), ("rum", "冧酒"), ("vodka", "伏特加"),
    // 日常
    ("bus", "巴士"), ("taxi", "的士"), ("store", "士多"),
    ("sofa", "梳化"), ("lift", "唞"), ("ball", "波"),
    ("smart", "醒目"), ("cool", "酷"), ("party", "派對"),
    ("size", "碼"), ("file", "快勞"), ("boss", "老細"),
    ("tips", "貼士"), ("band", "夾子"), ("bye", "拜"),
    ("check", "執"), ("sorry", "唔好意思"), ("ok", "得"),
    // 科技
    ("fire", "火"), ("block", "磚"), ("chain", "鏈"),
    ("hash", "雜湊"), ("key", "鎖匙"), ("coin", "銀仔"),
    ("token", "代幣"), ("wallet", "銀包"), ("node", "節點"),
    ("mesh", "網"), ("peer", "友"), ("proof", "證"),
];

pub fn transliterate_sentence(sentence: &str) -> (String, Vec<(String, String)>) {
    let mut result = String::new();
    let mut mappings: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    let chars: Vec<char> = sentence.chars().collect();

    while i < chars.len() {
        if chars[i].is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            let eng: String = chars[start..i].iter().collect();
            let eng_lower = eng.to_lowercase();
            let mut found = false;
            for &(en, cant) in ENG_TO_CANT {
                if eng_lower == en {
                    result.push_str(cant);
                    mappings.push((eng.clone(), cant.to_string()));
                    found = true;
                    break;
                }
            }
            if !found {
                result.push_str(&eng);
            }
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }
    (result, mappings)
}

pub fn decompose_with_fallback(text: &str, key: &[u8]) -> Vec<char> {
    let mut radicals = Vec::new();
    for (ci, ch) in text.chars().enumerate() {
        let s = ch.to_string();
        let mut found = false;
        for &(cant, cj) in CANT_CANGJIE {
            if s == cant {
                for r in cj.chars() {
                    radicals.push(r);
                }
                found = true;
                break;
            }
        }
        if !found && CANGJIE_RADICALS.contains(&ch) {
            radicals.push(ch);
            found = true;
        }
        if !found && !ch.is_ascii() && !ch.is_whitespace() {
            let code = ch as u32;
            let b1 = (code & 0xFF) as u8;
            let b2 = ((code >> 8) & 0xFF) as u8;
            let k = key[ci % key.len()];
            radicals.push(CANGJIE_RADICALS[(b1 ^ k) as usize % CANGJIE_RADICALS.len()]);
            radicals.push(CANGJIE_RADICALS[(b2 ^ k) as usize % CANGJIE_RADICALS.len()]);
        }
    }
    radicals
}

pub fn create_unified_address(sentence: &str, key: &[u8]) -> (String, String, Vec<(String, String)>) {
    let (transliterated, mappings) = transliterate_sentence(sentence);
    let radicals = decompose_with_fallback(&transliterated, key);
    if radicals.is_empty() {
        return (String::new(), String::new(), mappings);
    }
    let scrambled = scramble_radicals(&radicals, key);
    let fire_chunks: Vec<String> = scrambled.chunks(3)
        .map(|c| c.iter().collect::<String>())
        .collect();
    let fire_addr = fire_chunks.join("·");

    let card_words: Vec<&str> = key.iter().take(6)
        .map(|b| CANTWORDS[*b as usize])
        .collect();
    let card_addr = card_words.join("·");

    (fire_addr, card_addr, mappings)
}
