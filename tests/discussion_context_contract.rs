//! #323/#266 前端链路契约回归：
//! 1) /compare 与 /oa-response 讨论上下文走 `discussion_context` 字段，history 只含 user/assistant；
//! 2) /idea 支持 `?idea_id=` 与 `?id=` 恢复，且存在 URL 参数时不被 sessionStorage 快照覆盖。

#[test]
fn compare_discussion_sends_context_separately_and_never_puts_system_in_history() {
    let html = include_str!("../templates/compare.html");
    assert!(
        html.contains("discussionContext = ctx;\n        discussionHistory = [];"),
        "compare 讨论上下文必须独立保存，history 不得再塞 system 条目"
    );
    assert!(
        html.contains("discussion_context: discussionContext"),
        "/api/ai/chat 请求体必须携带 discussion_context"
    );
    assert!(
        !html.contains("discussionHistory = [['system'"),
        "history 中禁止出现 system 角色（会被后端 100% 拒答）"
    );
    assert!(
        html.contains("pair[0] === 'system'"),
        "旧 sessionStorage 中的 system 上下文必须迁移到 discussionContext 而不是丢弃"
    );
}

#[test]
fn oa_discussion_transcript_uses_separate_context_and_non_system_history() {
    let html = include_str!("../templates/office_action_response.html");
    assert!(html.contains("var discussionContext = '';"));
    assert!(html.contains("discussionContext = ctx;\n        discussionHistory = [];"));
    assert!(
        html.contains("discussion_context: discussionContext"),
        "OA 讨论请求必须携带 discussion_context"
    );
    assert!(
        !html.contains("['system', ctx"),
        "OA history 不得再以 system 条目存上下文"
    );
    assert!(
        html.contains("discussionTranscriptCodeBlock(discussionContext)"),
        "导出转录必须仍然包含独立上下文块"
    );
    assert!(
        html.contains("discussionTranscriptRoleLabel('system')"),
        "独立上下文导出时必须保留 system 角色标题，不能只显示无来源代码块"
    );
    assert!(
        html.contains("messages.push([discussionHistory[i][0], discussionHistory[i][1]])"),
        "AI 结论请求必须恢复 [role, content] 二元组，不能把时间戳作为第三个数组元素发送"
    );
    assert!(
        html.contains(
            "var apiHistory = discussionHistory.map(function(h) { return [h[0], h[1]]; });"
        ),
        "流式对话请求必须剥离本地导出用时间戳，仅发送 [role, content] 二元组"
    );
    assert!(
        html.contains("for (let i = 0; i < discussionHistory.length; i++)"),
        "导出/结论遍历必须从第 0 条（user）开始，旧代码从 1 开始会漏首句"
    );
}

#[test]
fn idea_page_restores_from_url_id_and_idea_id() {
    let html = include_str!("../templates/idea.html");
    assert!(
        html.contains("urlParams.get('id') || urlParams.get('idea_id')"),
        "/idea 必须同时兼容 ?id= 与 ?idea_id="
    );
    assert!(
        html.contains("if (urlParams.get('idea_id') || urlParams.get('id')) return;"),
        "带 URL idea 参数时不得用 sessionStorage 旧快照覆盖"
    );
    assert!(
        html.contains("async function initIdeaPageFromUrl()"),
        "/idea 启动入口必须调用 URL 参数恢复流程"
    );
}
