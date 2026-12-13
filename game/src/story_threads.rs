//! 从既有回执和本局读数找出下一场需要处理的事。

use crate::game::{fmt_n, City, MARKET_EMPTY_STOCK};
use crate::story::Story;

#[derive(Clone, Copy)]
pub enum Thread {
    Water,
    Passage,
    Food,
    Health,
    Work,
    Return,
}

impl Thread {
    pub fn name(self) -> &'static str {
        match self {
            Self::Water => "守堤与治水",
            Self::Passage => "撤人与渡路",
            Self::Food => "赈济与粮路",
            Self::Health => "棚户与照料",
            Self::Work => "工班与钱粮",
            Self::Return => "退水与复业",
        }
    }
}

pub fn event(id: &str) -> Option<Thread> {
    use Thread::*;
    Some(match id {
        "strategy_briefing" | "opening" | "xiangfu_reports" | "xiangfu_watch" | "xiangfu_verify"
        | "xiangfu_wait" | "oldman" | "piping" | "crack" | "wood" | "peak1" | "peak2"
        | "river" | "ev_new_river" | "ask_laodu" | "ask_he" | "ask_zheng" => Water,
        "xiangfu_gate" | "refugees" | "ev_gate_cry" | "shared_ferry" | "ferry_names"
        | "ferry_food" | "ferry_lantern" | "ask_fan" | "ask_shen" | "return_ferry" => Passage,
        "xiangfu_names" | "xiangfu_grain" | "riot" | "relief_queue" | "relief_visit" | "relief_wait"
        | "tax" | "courtcall" | "price" | "mold" | "neighbor" | "gentry_close" | "merchant_gouge"
        | "refugee_mob" | "ev_sold_high" | "standoff_grain" | "power_merchant_farmer"
        | "ask_qian" | "ask_ye" | "ask_tang" | "ask_zhao" | "tickets" | "tickets_join"
        | "tickets_provisional" | "tickets_missing" | "kitchens" | "kitchen_sides"
        | "kitchen_rice" | "kitchen_queue" => Food,
        "plague" | "well" | "corpse" | "doctor" | "ev_crowded" | "power_gentry_refugee"
        | "clinic" | "clinic_visit" | "clinic_line" | "clinic_neighbours" | "bank_keys" => Health,
        "xiangfu_supply" | "censor" | "rumor" | "mutiny" | "song" | "merchant" | "labor_strike"
        | "ev_bribe" | "ev_levied" | "standoff_labor" | "standoff_levy" | "ev_favor_debt"
        | "court_session" | "power_labor_gentry" | "ask_wang" | "estimate" | "estimate_copy"
        | "estimate_debt" | "estimate_village" | "village_bank" | "bank_roster" | "bank_absent"
        | "audit_clear" | "audit_debt" | "audit_paid" | "audit_village" => Work,
        "bandits" | "return_check" | "last" | "locust" | "farmer_flee" | "review" | "review_reopen"
        | "review_check" | "review_meals" | "review_wait" | "restart_land" | "restart_wages"
        | "restart_seed" | "restart_wait" => Return,
        _ => return None,
    })
}

pub fn case(id: usize) -> Option<Thread> {
    use Thread::*;
    Some(match id {
        1 | 2 | 5 | 6 | 29 => Water,
        3 | 4 | 19..=22 => Passage,
        7..=9 | 11..=15 => Food,
        16..=18 | 23 => Health,
        10 | 24..=26 | 30 | 33 => Work,
        27 | 28 | 31 | 32 | 34 => Return,
        _ => return None,
    })
}

pub fn neighbor(kind: crate::neighbors::AskKind) -> Thread {
    use crate::neighbors::AskKind::*;
    match kind {
        Water | Corvee | Haul => Thread::Water,
        Boat | Refugee => Thread::Passage,
        Grain => Thread::Food,
        Complaint => Thread::Work,
    }
}

pub type Trail = [&'static str; 3];

pub fn case_trail(id: usize, story: &Story) -> Option<Trail> {
    let landing = if story.route { "水牌上有验过的回岸处" } else { "回岸的水路尚待试船" };
    let homes = if story.registered { "赈务回执留有实际住处" } else { "旧票仍指向搬离的棚，得找邻人带路" };
    let wages = match story.completed_choice(24) {
        Some(0) => "旧工钱已发，签领底联还在",
        Some(1) => "一班靠口粮留下，工钱仍在账上",
        Some(2) => "有人带欠条离班",
        _ if story.missed(24) => "上次没等到回批，工人已离班",
        _ => "手头只有准支批文，须核谁已实领",
    };
    Some(match id {
        1 => ["东堤脚断了两根桩", "旧绳还指着先前的岸沿", "跟老杜确认哪些地方不能再靠船"],
        2 => ["东堤脚受冲，整段工估退回", if story.surveyed { "断桩旁已有实勘图，可先报明险段" } else { "打桩处和旧岸还没对过，要先划清施工范围" }, "定先护险脚、合勘靠点，还是先催回文"],
        4 => ["原卸点附近浑泥伤船", if story.completed_choice(1) == Some(0) { "老杜已画出断桩下的禁靠处" } else { "避开软岸后，回程仍须另验" }, "跟许三娘验一条能返航的短线"],
        6 => ["来水撞向西北墙脚", match story.completed_choice(5) {
            Some(1) => "原卸点让给先撤的住户",
            Some(2) => "换了守班，原卸料时辰已改",
            _ => "整石没法在旧埠顺利卸下",
        }, "查高岸另卸，给搬石的人留退路"],
        7 => [if story.gate_flooded() { "南门低巷进水，买米人绕到四街" } else { "四街粮铺闭门，住户排队买米" }, "两家铺只肯拿自有存货试卖", "定试开、近处平粜，或先找人护卸"],
        9 => ["主仓订下朱仙镇的赈粮", landing, "把县船接到能过斗验量的埠头"],
        11 if story.completed_choice(7).is_some() => ["四街先试过开市", "这一趟卸粮班没到，铺门再合上", "核本趟船脚和收粮单"],
        12 => [if story.gate_summary().is_some() { "南门结报只点了上岸的人" } else { "低处进水，住户搬到高棚" }, "旧粥票找不到新棚名册上的户", "定要不要把这些人的现住处补进册"],
        13 | 14 => ["上高地后，有借住的人没领到口粮", if story.registered { "手里已有部分实住地址，可以先按址找人" } else { "旧票只写搬家前的地点，借住户还要有人指门" }, if id == 13 { "先让漏登住户吃上，再确认谁借住在哪儿" } else { "对实领与未送到的米，修正发放簿" }],
        17 => ["粥棚有几只碗接连没人拿", homes, "去找没来领粥的人，分清迁走与卧病"],
        18 if story.completed_choice(16) == Some(0) || story.completed_choice(17).is_some() =>
            ["药食送到走不动的人身边", "白日领粥和夜里送饭在同一处堵住", "验背路，定夜里接手的人"],
        19 => ["回船只载来半舱粮", landing, "决定候船的人先走，还是先把岸上接应办妥"],
        20 if story.completed_choice(19).is_some() => ["渡口先料理了一批候船的人", if story.completed_choice(19) == Some(2) { "只做了岸上接应，渡班还没定" } else { "回单留了上岸去向，仍有人没铺位" }, "分别安排投亲、安置和留守住户"],
        21 => ["几班船的预约挤在一起", if story.has_unpaid_boatmen() { "船娘手里还有上趟未兑的脚价签" } else if story.route { "短程已有回航水牌，可以安排接力" } else { "船牌有了，仍得确认短程从哪儿返回" }, "对船牌和船脚簿，排出救急的一班"],
        23 if story.completed_choice(20).is_some() => ["撤单上分清了几路人", "两处住人的屋都缺煮水和晾被的柴", "按实际留住的人轮送这一车柴"],
        24 => ["两班人已经搬完料", "有人有工牌，手上却没有领钱", "把签收人和实际到手的银对清"],
        25 | 30 => ["堤工换班，旧工账随之翻出", wages, if id == 25 { "分开安排雇工和各坊来协守的人" } else { "用领钱人的底联核实该补的旧欠" }],
        28 if story.completed_choice(27).is_some() => ["退水后，借住的人和原来耕田的人各找凭据", if story.completed_choice(27) == Some(2) { "借住地已查，深泥下的田界待勘" } else { "旧界点与见证人可供核对" }, "把口粮、缓租和缓征分开办"],
        31 if story.completed_choice(16) == Some(0) || story.completed_choice(18) == Some(0) =>
            ["先前给病棚留了背门送饭路", "被借来铺路的门板如今要归还", "先定谁还走此路，再验陆上替路或排短舟"],
        34 if story.registered => ["叶嫂拿来两次递的状纸", "旧址和赈务回执上的现住处对不上", "去实际住处核来人所求"],
        _ => return None,
    })
}

pub fn event_trail(id: &str, city: &City, story: &Story) -> Option<Trail> {
    Some(match id {
        "estimate" => ["东堤险处需要护脚，整段估工又被退回", match story.completed_choice(2) {
            Some(0) => "断桩旁已用县里的柳料先护住",
            Some(_) => "已查靠点或催文，整段大修还未动工",
            None => "现价和先前核准的数对不上",
        }, "把今晚急用的料和待批的工程分开"],
        "estimate_debt" => ["县里先垫银卸木", "木价欠单和搬木人的签收混在一起", "先确认工钱能否实付，货价另核"],
        "audit_paid" => ["工估退回后先垫过木料", "脚夫工钱已实兑，逐人留了领签", "分开对实领的工钱和待核的料款"],
        "audit_debt" => ["木料已经卸岸", "前次的工钱没有实兑", "按签领核谁仍没拿到工钱"],
        "kitchens" if story.gate_flooded() =>
            ["南门结报记着低巷进水", "锅在高处，西洼几户被水隔开", "定近处设灶，还是按能否开火分粮"],
        "xiangfu_grain" => ["西洼来请发眼下的口粮", if city.xiangfu_checked { "先前补查西洼，几户姓名已经进册" } else { "旧册还有漏户，按原簿唱名会漏发" }, "定用官米、折银，还是照哪份册发放"],
        "tickets" if story.completed_choice(12).is_some() =>
            ["迁到高地后，原来的领粮票还在手里", if story.registered { "新住处有记录，这张票还要查实领" } else { "票仍写旧棚，发粮簿上找不全人" }, "把票、现住处和是否已经领过分开核对"],
        "review" if story.registered =>
            ["从赈册已经能找到住棚的人", "借住在哪里与靠哪片田吃饭是两笔事", "按人户和田亩分别呈报"],
        _ => return None,
    })
}

pub fn case_context(id: usize, story: &Story) -> Option<String> {
    let note = match id {
        3 => return story.gate_summary().map(|summary| format!("{summary} 这次另有一批门外住户要接，南门先前的结报不能当成今天的名单。")),
        4 if story.completed_choice(1) == Some(0) => "老杜已经划出东堤的禁靠位置。那张图能避开坏岸，许三娘这次还要查船从哪儿回来。",
        6 if story.completed_choice(5) == Some(1) => "上一案先让墙背住户过路，原卸料点停用。范司事这才要给整石另找靠岸处。",
        6 if story.completed_choice(5) == Some(2) => "西北角上一班分短班守险，原卸料时辰挪到后半夜。整石要另验现在的靠点，旧时辰不能再照用。",
        7 if story.gate_flooded() => "南门抢险时低巷已经进水。买米的人现在都绕来四街的干路，铺户得腾出人来分队，才能重新开门。",
        8 if story.completed_choice(7).is_some() => "四街先前排过一次开市，这回买主拿来两张票。一张是官售的，一张是街尾铺子的，短量要按票找经手人。",
        9 if story.route => "许三娘已把短程回岸处标在水牌上，渡船少耗一小时；朱仙镇的粮仍要到岸过斗才算入仓。",
        11 if story.completed_choice(7).is_some() => "四街上回已定过试卖或开门时辰。这次店门合上，是卸粮班没有到，先对这趟脚价和收粮单。",
        12 if story.completed_choice(3).is_some() => "郑门军的回报只记谁过了险处。发粥得知道人现在住哪座棚，孙禾正在补这一张单。",
        12 if story.gate_summary().is_some() => "南门结报已经点过上岸的人。搬到高处之后，还得把新住处和原来的领粥票对上。",
        13 if story.missed(12) =>
            "上次迁棚时，卞四先把能走的人领上了坡，旧票来不及逐户核对。叶嫂这回来找县里，是因为借住在她附近的人仍没上榜。",
        13 => match story.completed_choice(12) {
            Some(0) => "孙禾对过坡下旧票和高地名册。叶嫂这两户是借住在邻门里的，只有门牌还认不出是哪一家。",
            Some(1) => "上一回分了两处锅。这次拦住人的不是远近：叶嫂说借住的两户到了锅边，名字仍没写进去。",
            Some(2) => "高地的锅给晚到的人留过份。叶嫂发现还有两户到了也领不到，他们的姓名没有登上本地名册。",
            _ => return None,
        },
        14 if story.completed_choice(13) == Some(0) => "叶嫂领人核过借住地。唐户书现在要把发放簿勾到同一户，免得换一处地址就被记成领过两回。",
        17 if story.registered => "先前查访的回执记了现住处。方医者照着回执去找空碗的主人，这趟可少问一小时的路。",
        17 if !story.registered => "暂未把借住地址逐户核实。方医者得多花一小时问路，才知道空碗的主人搬了家、还是卧病没来。",
        18 if story.completed_choice(17) == Some(2) => "上回先找到了最急的一户，其他门牌还待回访。净照请你为已经落实的人先定送水饭的夜路。",
        18 if story.completed_choice(17).is_some() => "上一趟查到几户没来领粥的人。要接着送水饭，净照请你把夜班和白日领粥的路分开。",
        18 if story.completed_choice(16) == Some(0) => "借后房时已经分出送饭和领粥的路。这次要把两位交接人和夜里还能走的路记进簿里。",
        18 if story.completed_choice(16).is_some() => "上一案先安置或上门查看。这次才到病棚议两条脚路和夜里的交接人。",
        19 if story.route => "许三娘已经走过回岸线，遇急还能用原先验好的短程。这趟仍得决定哪份人、货先上船。",
        20 if story.completed_choice(19) == Some(2) => "上一案只在岸上送水饭，渡班还没定。王里正先登记等船人的去处，免得船到了才发现岸上没有铺位。",
        20 if story.completed_choice(19).is_some() => "上一趟已留下接人的回单。王里正现在核对上岸的人有没有过夜去处，另给还等船的人留接应坡。",
        21 if story.completed_choice(19) == Some(1) => "上次先叫小舟出发，只付了一部分船钱。今天的欠脚签要照这笔旧账办。",
        21 if story.completed_choice(19) == Some(0) => "前趟短舟已经实付脚价。今天只核预约和急班，原趟钱不用再支。",
        21 if story.completed_choice(20) == Some(0) => "上一案分过投亲与留棚的名单。许三娘带船牌来核对这两路人的接应次序。",
        21 if story.completed_choice(20) == Some(1) => "上回先送走走不动的人，其余人另约在坡上接应。许三娘来核那张约定的船牌。",
        21 if story.completed_choice(20) == Some(2) => "王里正已经验了留在岸上的人能往哪儿退。那是陆路，许三娘仍须另排接人的船。",
        23 if story.completed_choice(20) == Some(2) => "王里正给留下的人查了退路，也保留了合住点。裴婆婆要给仍在这些屋里的人轮送一车柴。",
        23 if story.completed_choice(20) == Some(1) => "上回先接走走不动的人，另给可结伴的人留了接应坡。裴婆婆要按两处实际住下的人分柴。",
        23 if story.completed_choice(20) == Some(0) => "撤单分过投亲和官棚两路。裴婆婆这回问的是留棚的人怎么轮柴，投亲住户仍另记。",
        25 if story.missed(24) => "工牌一案逾期，旧班离开了十二人。自愿协守能补短班，旧工钱仍在县账待兑。",
        25 if story.completed_choice(24) == Some(1) => "上一案先给口粮留了短班，工钱仍欠着。马守义能带来各坊的志愿班，不能用来冲销雇工的旧账。",
        25 if story.completed_choice(24) == Some(2) => "上回停工，十二个可调工人离班。自愿协守能暂补空岗，郭二成手上的工价欠条仍要另外兑。",
        25 if story.completed_choice(24) == Some(0) => "前两班工钱已经实付。郭二成领的是复工后的雇班；马守义带的是各坊临时来守的人。",
        28 if story.completed_choice(27) == Some(0) => "田界、实耕户和临时住户已分册。裴婆婆这回还要把缓征、缓租和今日口粮分作三笔。",
        28 if story.completed_choice(27) == Some(1) => "双方见证人报过泥线和原界点。裴婆婆请你凭证人另议租期，口粮另办。",
        28 if story.completed_choice(27) == Some(2) => "先前只查了借住地，深泥下的田界仍待复勘。裴婆婆请你先议口粮和能否延租。",
        30 if story.completed_choice(24) == Some(0) => "郭二成领来的前两班已经实兑，这次核那一页签领和原批文，避免重发。",
        30 if story.completed_choice(24) == Some(1) => "上回靠先发口粮留下一班。那份口粮并没抵工钱，陆县丞今天要核谁还没实领。",
        30 if story.completed_choice(24) == Some(2) => "工牌那一案放走了一班人，账上仍有旧欠。陆县丞要找本人核实，能兑的兑了，离班人才能重新点回。",
        31 if story.completed_choice(16) == Some(0) || story.completed_choice(18) == Some(0) => "先前病棚专门留了走背门的送饭路。先把门板还了，这条线上的人今夜要改路。",
        31 if story.completed_choice(16).is_some() || story.completed_choice(18).is_some() => "先前有过借屋、迁人或上门查访。仍在病棚的住户还得靠这条板路送水饭。",
        34 if story.registered => "县里已在某些赈务补过现住处。叶嫂这两份状纸仍各用一处已经搬离的地址，她来请你把查访改到实际住处。",
        _ => return None,
    };
    Some(note.into())
}

pub fn event_context(id: &str, city: &City, story: &Story) -> Option<String> {
    let note = match id {
        "strategy_briefing" if story.surveyed => "老杜与你验过断桩附近的靠船点。险处已有实勘，接下来决定先把这一笔钱和工班用在哪里。",
        "estimate" if story.completed_choice(2) == Some(0) => "断桩旁已用县里的柳料抢护。这次退回的是整段工程估价，现价与准拨数仍要分开核清。",
        "estimate" if story.completed_choice(2).is_some() => "断桩一案只安排查勘或催回批，整段大修仍须重报。陆县丞拿来现价，看看今夜能先买到什么。",
        "refugees" if story.gate_summary().is_some() => return story.gate_summary().map(|note| format!("{note} 邻县新来的一批住户还在门外，县里要另算地方和口粮。")),
        "tickets" if story.registered => "此前有人按现住处补过赈册。叶嫂手上这张仍是上一轮领粮票，要先问这一轮发过没有，再决定能不能沿用。",
        "tickets" if story.completed_choice(12).is_some() => "此前挪锅救过急，领粮还沿用旧地址。叶嫂进了新棚，票和册便对不上。",
        "kitchens" if story.gate_flooded() => "南门抢险结报记着水进了低巷。开粥处在城南高处，西洼还有几户得走那条低路；今天叶嫂请你想办法把口粮送到他们够得着的地方。",
        "clinic" if story.registered => "赈册上已有实住地址，能指出哪些房里有人。方医者还要照着它走一遍，确认谁自己走得到药点。",
        "village_bank" if city.draft_count >= 2 => "县里已经办过多轮征夫。守官堤和守村口小堤要的是同一批熟手，王里正来谈如何换班。",
        "standoff_labor" | "power_labor_gentry" | "labor_strike" if story.arrears() => "县案中已有一笔船脚或工钱欠着。今夜还要借船、叫人上堤，得先看谁仍肯来、哪笔已经实付。",
        "bandits" | "return_check" if story.registered => "发赈的册上留着现住处，能找到仍靠接应的人。要回村，还得另外认原屋的路和能下种的田。",
        "review" | "restart_land" if story.registered => "赈册能找到住在棚里的人，这次还要弄清他靠哪片田吃饭。租地、临住和已经领到的口粮各有一张凭据。",
        "last" if story.route || story.registered || story.arrears() => return Some(handover(story).join(" ")),
        _ => return None,
    };
    Some(note.into())
}

pub fn event_choice(id: &str, index: usize, city: &City) -> Option<String> {
    let reason = match (id, index) {
        ("standoff_grain", 1) | ("kitchens", 0 | 1) if city.scenario_porridge =>
            "这笔赈食办成后，自当天起有三日救急时效。它能暂压断供引起的粮行聚众，市粮周转和米价仍按原账结算。",
        ("xiangfu_grain", 1) => {
            if city.indemnity_buys_rice() { return Some("街巷通行，米价和存粮也够用。灾户拿银能买到米。".into()); }
            let mut reasons = Vec::new();
            if city.flood > 0.0 { reasons.push("街巷尚有积水".into()); }
            if city.price >= 0.65 { reasons.push(format!("米价 {:.2} 两／石，已到六钱五", city.price)); }
            if city.precise_story_records && city.midseason_relief && city.market_stock <= MARKET_EMPTY_STOCK {
                reasons.push(format!("粮铺只剩 {:.2} 日周转粮，至多够四分之三日", city.market_stock));
            }
            return Some(format!("{}。此时折银，灾户也买不到米。", reasons.join("，")));
        }
        ("xiangfu_grain", 2) if city.xiangfu_checked =>
            "此前补录过西洼的住户。点这本册，能叫到先前漏掉的几户。",
        ("xiangfu_grain", 2) => "西洼仍有住户未核进册。只照眼下的名单发，会再次漏掉他们。",
        ("courtcall", 0) | ("tax", 0) => {
            let (grain, fee) = if id == "courtcall" { (2000.0, 600.0) } else { (2600.0, 900.0) };
            let nights = grain / city.daily_grain_need().max(1.0);
            return Some(format!("照本局人口，这笔粮约抵 {nights:.1} 夜口粮。{fee:.0} 两是公文随拨的工运费，米仍须从本县仓账实扣。"));
        }
        ("courtcall", 1) => "保下本县的护堤班和口粮。报府要占用核账与送文的钱，也会影响上级对县里的评价。",
        ("courtcall", 2) => "银能折抵一部分拨粮，代价是县库少了可用来买料、雇船的现银。",
        ("shared_ferry", 0) => "救人的先上船。渡船靠岸后，本县才能确认高地接到了哪几个人。",
        ("shared_ferry", 1) => "仓粮等卸货才增加。岸路可另引人，走不了的仍需再排船。",
        ("shared_ferry", 2) => "县里留下救急船。没有差船接的住户，只能等岸上接应。",
        ("village_bank", 0) => "用县力帮村里维持小堤，换他们腾出一班熟手。换班时辰仍须实点到岗。",
        ("village_bank", 1) => "保县堤的人手，另外花钱粮接低村住户，村边小堤的缺班仍得由乡里补。",
        ("village_bank", 2) => "省下县里工料。两处各守其地，县里不能再指望村班来接岗。",
        ("clinic", 0) => "差役走到病人住处，能照应走不了的人。多出的粮、人和时间从县里支。",
        ("clinic", 1) => "药点在粥厂边，先顾到得了的人。卧病者需另访，省下的班可留给别处。",
        ("clinic", 2) => "县里少派一班，送药送饭的路和时间由邻棚人来担。",
        ("review", 0) => "把受损的田和缺粮的人分开报。回文准了哪一项，日后便只能照那项办。",
        ("review", 1) => "县里可先发本县的粮。受损田亩能否缓征，仍要等上级回文。",
        ("review", 2) => "暂时保留钱粮和差班。仍未查到的人和田留在原册，眼下没有新凭据。",
        _ => return None,
    };
    Some(reason.into())
}

pub fn case_choice(id: usize, index: usize) -> Option<String> {
    let reason = match (id, index) {
        (2, 0) => "县银和当班人手先投到断桩旁，完工才抬东堤。整段大修须等会勘。",
        (2, 1) => "先把人和料能到哪儿查清，保留河工班去别处抢险。东堤眼下没有加高。",
        (2, 2) => "只催大修回文并带回水情，先省下钱和工班。这班不会动土。",
        (7, 0 | 1) => "用两铺存货或县仓米先稳住街价。本差不增加市粮周转；后续补货另看粮路。",
        (9, 0 | 1) => "拨渡船接运，实卸验量后只计入县仓。街铺补货另走市粮账。",
        (12, 1) => "钱粮和人手换两处近锅。没核对过的旧票和新住址仍要另查。",
        (12, 2) => "省钱省时，先在高地给晚到的人留份。住得远的仍要赶路，旧票也还没逐户对过。",
        (20, 2) | (33, 0 | 2) => "把陆路和接应位置记到这案的回执。渡船回航另查。",
        (22, 1) | (28, 0) | (30, 1) | (32, 0) =>
            "这趟核的是本案文书。病家查访仍要用逐户核过的现住地。",
        (24, 2) => "签条让离班人日后能追讨工钱。十二人今天离班；旧欠实付以后他们才回到可调班里。",
        (31, 0) => "先验通病棚和井边的陆上替路，再逐户归板。渡船回航另查。",
        (31, 1) => "继续用熟路，代价由借板人家承担。将到期日和夜里接应的人一同写清。",
        (31, 2) => "原路封起来，夜里的接应改用短舟，占原本也能运粮的渡班。",
        (34, 0) => "先做县里能立即查和发的，把当事人可凭收签再问的入口留下。",
        (34, 1) => "县府各留一联，换另一个经手人复查。新住处等实访回报后再认。",
        (34, 2) => "暂留线索给接手人，今天没有另拨粮或另派人查。",
        _ => return None,
    };
    Some(reason.into())
}

pub fn handover(story: &Story) -> Vec<String> {
    let mut notes = Vec::new();
    if let Some(note) = story.gate_summary() { notes.push(note); }
    if story.route { notes.push("验过的回航线继续用，县务渡船少绕一小时。".into()); }
    if story.registered { notes.push("现住处已补入部分赈册。还有找不到的人，沿旧址和现址两栏接着查。".into()); }
    if story.arrears() { notes.push("船脚或工钱仍有旧欠。已收到的准支文书和领据要分开核。".into()); }
    notes
}

pub fn shelter_or_meals(story: &Story, order: &crate::story::Order) -> Option<String> {
    use crate::story::Effect;
    match order.effect {
        Effect::Serve(people, _) if story.separate_county_aid => Some(format!("本次接济约 {} 人份", fmt_n(people))),
        Effect::Serve(_, _) | Effect::Support(_, _) if !story.separate_county_aid => Some("续办沿用开局的安置记账规则".into()),
        _ => None,
    }
}
