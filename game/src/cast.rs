//! 人物小传：来见知县的，都有名有姓，有所求。

pub struct Persona {
    /// 台词里用的名字，与 `Line::who` 一致。
    pub who: &'static str,
    pub role: &'static str,
    pub camp: &'static str,
    /// 此人此刻最想要什么，一句。
    pub stance: &'static str,
    /// 冠式，见 `bust()`。
    pub hat: u8,
    /// 星图里可以接着查的词；空串表示没有。
    pub term: &'static str,
}

const fn p(
    who: &'static str,
    role: &'static str,
    camp: &'static str,
    stance: &'static str,
    hat: u8,
    term: &'static str,
) -> Persona {
    Persona { who, role, camp, stance, hat, term }
}

static CAST: &[Persona] = &[
    p("顾衡", "玩家 · 祥符知县", "官", "调县役、掌灾册、护城门。遇到大工和跨县赈济，还要请府、省和河务官员协办。", 7, ""),
    p("老杜", "河工 · 老埽工头", "河工", "在堤上熬了二十年，只问一句：料够不够，人齐不齐。", 0, "埽"),
    p("师爷", "吏 · 幕中师爷", "吏", "替知县打算盘的人，话总往最坏处说。", 1, "钱粮"),
    p("陆县丞", "知县佐官 · 经核钱粮", "官", "先把准支、实发和欠款分别核清，再把可付的款与待查的旧单呈给知县顾衡批示。", 1, "县丞"),
    p("叶嫂", "城南 · 帮工与养家人", "流民", "带两个孩子在城里做活。棚号和门牌都换过，她始终留着第一次领粮的收据。", 5, "灾册"),
    p("方医者", "市井 · 应诊的郎中", "民", "随棚问病，担心能走到药铺的人病得反倒较轻。", 3, "煮赈"),
    p("薛委员", "府署 · 奉委勘灾", "官", "核灾也核账。遇到名册和现场对不上，先请当地经手的人来回话。", 7, "勘灾"),
    p("沈敬之", "士绅 · 城中首户", "士绅", "沈家仓里的粮够半城人吃一冬。他要体面，也要免役。", 2, "义仓"),
    p("沈府管事", "士绅 · 沈府管事", "士绅", "替沈家传话。礼数周全，寸步不让。", 2, "义仓"),
    p("王里正", "祥符近郊 · 村中里正", "农户", "十个村的壮丁都从他册上过。他护着田，也护着人。", 3, "夫役"),
    p("钱掌柜", "商贾 · 米行掌事", "商贾", "城里米价一半看他的脸色。他要官价，也要船路。", 4, "漕运"),
    p("周三", "流民 · 城外流民之首", "流民", "从上游逃下来，带着三百口人。他不闹，也不退。", 5, "粥厂"),
    p("裴婆婆", "西洼 · 佃户", "农户", "记得西洼哪家住哪道门。她等着回田看一眼，也替不便出门的邻人领话。", 5, "勘灾"),
    p("孙禾", "西洼 · 帮邻里送信", "流民", "用炭在旧门板上记棚号。哪一户换了住处，他就重新走一趟。", 5, "灾册"),
    p("船娘", "许三娘 · 渡船船娘", "河工", "看得准吃水，也要收得回船脚。下水前，她要亲看返航口。", 6, "柳料"),
    p("郭二成", "官雇搬运领班", "河工", "亲点每趟出过力的人。工钱拿不到，他会领伙计到别处找活。", 0, "夫役"),
    p("何长铲", "城西南长铲夫", "河工", "先探泥有多深，才准没做过水工的人下锹。", 0, "夫役"),
    p("郑门军", "照看涵洞的门军", "官", "你问他何时闭门，他先要看内外两道水签。", 8, "报汛"),
    p("范司事", "宣防局 · 经办河务", "官", "能调重料，要县里说准哪一岸有人卸、哪一班船能回。", 7, "河工"),
    p("顾石娘", "街坊散料卖户", "民", "哪篓碎砖交官，哪篓留着补家里门槛，要当面点清。", 5, "钱粮"),
    p("赵五", "四街递话人 · 杂货铺", "商贾", "哪条街愿开、哪条街只愿短帮一班，他各带一张话回。", 4, "米价"),
    p("唐户书", "县署 · 管田粮册", "吏", "认田号极快，借住人和实际耕田的名字得另去找人核。", 1, "灾册"),
    p("卞四", "里老所荐粥厂司事", "民", "守灶不能只看锅里有多少米，还得看下一班是否有人。", 3, "粥厂"),
    p("净照", "出借偏院的寺僧", "民", "愿为无处避水的人借两间干屋，得先说妥谁送柴水、谁守夜。", 3, "煮赈"),
    p("马守义", "本坊协守的联络人", "民", "按每家能给的时辰招助守人，协守和官雇的牌分开记。", 3, "夫役"),
    p("御史", "官 · 巡河御史", "官", "京城来的眼睛，记功也记过，只看账目与堤工。", 7, "考成"),
    p("来使", "开封府 · 府差", "官", "送来府衙催拨河工粮的公文，把县里的仓账和回文带回府衙。", 7, "开封府"),
    p("漕差", "开封府 · 递催漕文书的差役", "官", "带来应交漕粮的数目，也收县里报灾请免的文书。", 7, "漕粮"),
    p("使者", "官 · 催饷使者", "官", "奉部文而来，只认期限，不听难处。", 7, "协饷"),
    p("守备", "官 · 城守备", "官", "手下三百兵，三个月没关饷。刀拔不拔，看他一句话。", 8, "军饷"),
    p("兵卒", "官 · 守城兵卒", "官", "饷银欠了三个月。守城是差事，也是活路。", 8, "军饷"),
    p("仓吏", "祥符县仓 · 管账与出纳", "吏", "禀报有多少存粮，奉批出纳，再把实发数记入仓簿。", 1, "常平仓"),
    p("急脚", "吏 · 递报急脚", "吏", "跑死过两匹马。报上的日子，比报上的话更要紧。", 3, "塘报"),
    p("随行书吏", "吏 · 御史随员", "吏", "将批过的工费与实际发出的工钱分开记，随核查结果报给御史。", 1, "考成"),
    p("探子", "吏 · 塘报探子", "吏", "从溃兵里回来的人，知道城东废寺里有多少把刀。", 3, "塘报"),
    p("妇人", "流民 · 街口妇人", "流民", "怀里揣着最后半升米，只问今晚拿什么下锅。", 5, "粥厂"),
    p("买米人", "流民 · 买米人", "流民", "一斗米半日工钱。价再涨，就只能看着。", 5, "米价"),
    p("料商", "商贾 · 料场商", "商贾", "秸料、柳枝、麻绳，汛期一天一个价。", 4, "秸料"),
    p("老农", "农户 · 开封城外", "农户", "一亩打不出两石粮。摊派下来，他先卖牛。", 3, "摊派"),
];

static UNKNOWN_GENTRY: Persona = p("乡绅", "士绅 · 城中乡绅", "士绅", "城里有田有仓的人，先看风向，再开口。", 2, "义仓");
static UNKNOWN_FARMER: Persona = p("乡民", "农户 · 祥符乡民", "农户", "田里等着人，堤上也等着人。", 3, "夫役");
static UNKNOWN_MERCHANT: Persona = p("商人", "商贾 · 城中商人", "商贾", "做买卖的，只认价与路。", 4, "漕运");
static UNKNOWN_REFUGEE: Persona = p("流民", "流民 · 城外流民", "流民", "逃难来的，只求一口热粥。", 5, "粥厂");
static UNKNOWN_LABOR: Persona = p("河工", "河工 · 堤上人", "河工", "一年两汛，拿命换工钱。", 0, "埽");
static UNKNOWN_CLERK: Persona = p("书吏", "吏 · 衙门书吏", "吏", "照册办事，也照册记功过。", 1, "钱粮");
static UNKNOWN_OFFICIAL: Persona = p("差官", "官 · 上官差遣", "官", "奉差而来，问的是期限与数目。", 7, "考成");

pub fn find(who: &str) -> &'static Persona {
    let who = if who == "许三娘" { "船娘" } else { who };
    if let Some(hit) = CAST.iter().find(|p| p.who == who) {
        return hit;
    }
    match who {
        "士绅" | "乡绅" => &UNKNOWN_GENTRY,
        "农户" | "乡民" | "里正" => &UNKNOWN_FARMER,
        "商贾" | "商人" | "掌柜" => &UNKNOWN_MERCHANT,
        "流民" | "为首者" | "为首流民" => &UNKNOWN_REFUGEE,
        "河工" | "老埽工" | "老河工" => &UNKNOWN_LABOR,
        "官" | "差官" => &UNKNOWN_OFFICIAL,
        _ => &UNKNOWN_CLERK,
    }
}

fn tones(camp: &str) -> (&'static str, &'static str) {
    match camp {
        "士绅" => ("#7a6238", "#c8a464"),
        "农户" => ("#4d5c3d", "#93ad7c"),
        "商贾" => ("#3d5260", "#86aebe"),
        "流民" => ("#5e4436", "#b98c74"),
        "河工" => ("#55503f", "#b7a98a"),
        "官" => ("#5a4a2c", "#d5b978"),
        _ => ("#46443c", "#b0a894"),
    }
}

/// 优先使用绘制的半身像。没有专门形象的人沿用原小像。
pub fn bust(persona: &Persona) -> String {
    let portrait = match persona.who {
        "老杜" => Some(("xiangfu", 0)),
        "船娘" => Some(("xiangfu", 1)),
        "顾衡" => Some(("xiangfu", 2)),
        "叶嫂" => Some(("xiangfu", 3)),
        "郭二成" => Some(("xiangfu", 4)),
        "顾石娘" => Some(("xiangfu", 5)),
        "唐户书" => Some(("xiangfu", 6)),
        "赵五" => Some(("xiangfu", 7)),
        "马守义" => Some(("xiangfu", 8)),
        "方医者" => Some(("county", 0)),
        "薛委员" => Some(("county", 1)),
        "何长铲" => Some(("county", 2)),
        "郑门军" => Some(("county", 3)),
        "范司事" => Some(("county", 4)),
        "卞四" => Some(("county", 5)),
        "净照" => Some(("county", 6)),
        "守备" => Some(("county", 7)),
        "探子" => Some(("county", 8)),
        "使者" => Some(("civic", 0)),
        "买米人" => Some(("civic", 1)),
        "乡绅" => Some(("civic", 2)),
        "乡民" => Some(("civic", 3)),
        "商人" => Some(("civic", 4)),
        "流民" => Some(("civic", 5)),
        "书吏" => Some(("civic", 6)),
        "差官" => Some(("civic", 7)),
        "河工" => Some(("civic", 8)),
        "师爷" => Some(("main", 1)),
        "王里正" => Some(("main", 4)),
        "钱掌柜" => Some(("main", 5)),
        "沈敬之" => Some(("main", 6)),
        "妇人" => Some(("main", 7)),
        "兵卒" => Some(("main", 8)),
        "御史" => Some(("support", 0)),
        "仓吏" => Some(("support", 1)),
        "急脚" => Some(("support", 2)),
        "沈府管事" => Some(("support", 3)),
        "周三" => Some(("support", 4)),
        "裴婆婆" => Some(("west", 0)),
        "孙禾" => Some(("west", 1)),
        "陆县丞" => Some(("lu", 0)),
        "老农" => Some(("support", 5)),
        "料商" => Some(("support", 6)),
        "来使" | "漕差" => Some(("support", 7)),
        "随行书吏" => Some(("support", 8)),
        _ => None,
    };
    if let Some((set, slot)) = portrait {
        return format!(
            r#"<span class="bust painted-portrait" data-portrait-set="{set}" data-portrait="{slot}" aria-hidden="true"></span>"#
        );
    }
    let (robe, accent) = tones(persona.camp);
    let beard = if persona.hat == 6 {
        ""
    } else {
        r##"<path d="M45.5 66 q2.5 6 5 0 q-2.5 2 -5 0 Z" fill="#463d33" opacity=".85"/>"##
    };
    let hat = match persona.hat {
        0 => r##"<path d="M17 41 L48 17 L79 41 Q48 47 17 41 Z" fill="#bea170" stroke="#8b7448" stroke-width="1.4"/><path d="M25 38 Q48 29 71 38" fill="none" stroke="#8b7448" stroke-width="1" opacity=".65"/>"##,
        1 => r##"<path d="M31 34 Q48 23 65 34 L65 40 Q48 34 31 40 Z" fill="#26262a"/><path d="M31 35 L20 29 L20 39 L31 39 Z" fill="#26262a"/><path d="M65 35 L76 29 L76 39 L65 39 Z" fill="#26262a"/>"##,
        2 => r##"<path d="M30 37 Q48 24 66 37 L66 31 Q48 17 30 31 Z" fill="#2f2b26"/><path d="M38 30 Q48 26 58 30" fill="none" stroke="#6f6450" stroke-width="1.2"/>"##,
        3 => r##"<path d="M32 39 Q33 26 48 26 Q63 26 64 39 L64 33 Q56 28 48 28 Q40 28 32 33 Z" fill="#5f5741"/><path d="M63 30 L70 27 L69 34 Z" fill="#5f5741"/>"##,
        4 => r##"<path d="M34 38 Q34 21 48 21 Q62 21 62 38 Z" fill="#2b2d33"/><circle cx="48" cy="19" r="3" fill="#8a7448"/>"##,
        5 => r##"<path d="M30 46 Q26 26 39 21 Q43 14 50 19 Q58 14 63 25 Q69 33 65 47 Q57 40 48 42 Q40 40 30 46 Z" fill="#332a22"/>"##,
        6 => r##"<path d="M31 44 Q29 28 40 24 Q48 20 57 24 Q68 28 65 44 Q57 38 48 38 Q39 38 31 44 Z" fill="#221f1c"/><circle cx="49" cy="18" r="7" fill="#221f1c"/><path d="M42 17 Q49 14 56 18" fill="none" stroke="#6d6455" stroke-width="1"/>"##,
        7 => r##"<path d="M32 34 Q48 23 64 34 L64 41 Q48 35 32 41 Z" fill="#1f2024"/><path d="M32 36 L13 33 L13 41 L32 41 Z" fill="#1f2024"/><path d="M64 36 L83 33 L83 41 L64 41 Z" fill="#1f2024"/>"##,
        _ => r##"<path d="M31 38 Q31 23 48 23 Q65 23 65 38 L65 32 Q56 27 48 27 Q40 27 31 32 Z" fill="#3a3730"/><circle cx="48" cy="21" r="4" fill="#6a5b3f"/>"##,
    };
    format!(
        r##"<svg class="bust" viewBox="0 0 96 116" aria-hidden="true" focusable="false">\
<path d="M5 116 C8 92 22 84 38 79 L48 76 L58 79 C74 84 88 92 91 116 Z" fill="{robe}"/>\
<path d="M38 79 L48 101 L58 79" fill="none" stroke="{accent}" stroke-width="1.7" opacity=".85"/>\
<path d="M48 101 L48 116" stroke="{accent}" stroke-width="1.3" opacity=".55"/>\
<path d="M20 104 Q48 96 76 104" fill="none" stroke="#0b0f12" stroke-width="2" opacity=".22"/>\
<ellipse cx="48" cy="55" rx="15" ry="18" fill="#c2ab90"/>\
<path d="M33 55 Q33 39 48 37 Q63 39 63 55 L63 46 Q56 42 48 42 Q40 42 33 46 Z" fill="#2b2620"/>\
<path d="M39 49 Q43 46 47 49" fill="none" stroke="#3a332b" stroke-width="1.1" stroke-linecap="round"/>\
<path d="M49 49 Q53 46 57 49" fill="none" stroke="#3a332b" stroke-width="1.1" stroke-linecap="round"/>\
<circle cx="43" cy="54" r="1.5" fill="#3a332b"/>\
<circle cx="53" cy="54" r="1.5" fill="#3a332b"/>\
<path d="M48 56 q-1.5 4 0.6 5" fill="none" stroke="#a58d74" stroke-width="1.1" stroke-linecap="round"/>\
<path d="M44 65 q4 2.4 8 0" fill="none" stroke="#8c7560" stroke-width="1.4" stroke-linecap="round"/>\
{beard}\
{hat}\
</svg>"##,
        robe = robe,
        accent = accent,
        beard = beard,
        hat = hat
    )
}
