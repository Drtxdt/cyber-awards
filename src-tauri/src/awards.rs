use crate::models::FinalAward;

pub fn generate_final_award(
    developer_tools: usize,
    electron_apps: usize,
    node_versions: usize,
    python_environments: usize,
    full_stack_suite: bool,
) -> FinalAward {
    if full_stack_suite && developer_tools >= 8 {
        return FinalAward {
            title: "🏆 Windows 全栈模范居民".to_string(),
            easter_egg: Some(
                "经 Windows 荣誉委员会复核：Node、Rust、Python、Go、Java、Docker、WSL 与 IDE 方阵已全员到齐。您的电脑不是电脑，是现代软件工程展览馆。".to_string(),
            ),
        };
    }

    let title = if node_versions >= 5 {
        "🏆 Node.js 荣誉董事"
    } else if python_environments >= 6 {
        "🏆 Python 环境收藏家"
    } else if electron_apps >= 6 {
        "🏆 Electron 战略投资人"
    } else if developer_tools >= 10 {
        "🏆 编译器战略合作伙伴"
    } else {
        "🏆 Windows 模范居民"
    };

    FinalAward {
        title: title.to_string(),
        easter_egg: None,
    }
}
