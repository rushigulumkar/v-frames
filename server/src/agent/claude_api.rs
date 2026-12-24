//! Claude through its API, with Anthropic's own Rust library.

use anthropic::credentials::profiles::ConfigDir;
use anthropic::types::beta::messages::{
    BetaCacheControlEphemeral, BetaCompact20260112Edit, BetaContentBlock, BetaContentBlockParam, BetaContextManagementConfig, BetaFallbacksParam,
    BetaImageBlockParam, BetaMessage, BetaMessageParam, BetaStopReason, BetaTextBlockParam, BetaThinkingConfigAdaptive, BetaThinkingDisplayMode, BetaTool,
    BetaToolInputSchema, BetaToolResultBlockParam, BetaToolResultBlockParamContentItem, BetaToolUseBlock, MessageCreateParams,
};
use anthropic::types::models::ModelListParams;
use anthropic::{Client, ClientBuilder};
use serde_json::{Map, Value, json};

use super::services::{Part, Service, parts};
use super::steps::{Step, Used, label};
use super::{Turn, rules};
use crate::error::{AppError, Result};
use crate::mcp;

/// Room for one answer, with its thinking.
const MAX_TOKENS: i64 = 32_000;

/// How Claude sums up a long chat, so it can go on without the oldest messages.
const SUMMARY: &str = "Summarize the transcript inside <summary></summary> tags for the editor who goes on with this video. \
Keep what the person asked for and corrected, the approved plan, what was learned about each material, the edits made and why, the skills that were read and their rules that still matter, and what is left to do. \
Do not call any tools while writing this summary; respond with text only.";

/// Whether this computer already has a Claude sign-in or key that isn't v-frames' own.
pub fn found_here() -> bool {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    set("ANTHROPIC_API_KEY") || set("ANTHROPIC_AUTH_TOKEN") || ConfigDir::from_env().is_ok_and(|d| d.active_profile().and_then(|p| d.load(&p)).is_ok())
}

fn client(service: &Service) -> Result<Client> {
    let mut builder = ClientBuilder::from_env();
    if !service.key.is_empty() {
        builder = builder.api_key(&service.key);
    }
    builder.build().map_err(|e| AppError::bad(format!("Claude isn't connected: {e}")))
}

fn interrupted(e: &dyn std::error::Error) -> AppError {
    AppError::internal(format!("The answer from Claude was interrupted: {e}. Send your message again."))
}

fn problem(e: &anthropic::CallError) -> AppError {
    use anthropic::ApiErrorKind as Kind;
    let anthropic::CallError::Api(api) = e else {
        return interrupted(e);
    };
    match api.kind() {
        Kind::Authentication => AppError::internal("Claude refused the key. Open AI settings and enter it again."),
        Kind::PaymentRequired => AppError::internal("Your Claude account has no credit left for this. Add some in the Claude Console."),
        Kind::RateLimit => AppError::internal("Claude's limit for your account is reached. Wait a minute, then send your message again."),
        Kind::Overloaded => AppError::internal("Claude is very busy right now. Send your message again in a minute."),
        // these come back every time the same chat is sent, so the caller starts a fresh one
        Kind::BadRequest | Kind::ContentTooLarge | Kind::UnprocessableEntity => AppError::bad(format!("Claude refused the request: {e}")),
        _ => AppError::internal(format!("Claude reported a problem: {e}")),
    }
}

/// The models that can edit: v-frames needs the ones that decide themselves how long to think.
pub async fn models(service: &Service) -> Result<Vec<Value>> {
    let page = client(service)?.models().list(ModelListParams::new().limit(100)).await.map_err(|e| problem(&e))?;
    let fits = |m: &anthropic::types::models::ModelInfo| m.capabilities.as_ref().is_none_or(|c| c.thinking.types.adaptive.supported);
    Ok(page.data.iter().filter(|m| fits(m)).map(|m| json!({"id": m.id, "name": m.display_name})).collect())
}

/// Models that send short notes about what they are doing between tools.
fn tells_progress(model: &str) -> bool {
    ["claude-fable-5", "claude-opus-5-5", "claude-opus-5-6", "claude-sonnet-5-5", "claude-sonnet-5-6"].iter().any(|m| model.starts_with(m))
}

/// Models for which Anthropic can let another Claude answer when a safety check stops the first.
fn has_stand_in(model: &str) -> bool {
    ["claude-fable-5-1", "claude-fable-5-2", "claude-opus-5", "claude-sonnet-5-5", "claude-sonnet-5-6"].iter().any(|m| model.starts_with(m))
}

/// The same rules and tools every time: Claude's thinking only stays valid if nothing before it changes.
fn request(model: &str, chat: &[BetaMessageParam]) -> Result<MessageCreateParams> {
    let cached = BetaCacheControlEphemeral::new;
    let mut thinking = BetaThinkingConfigAdaptive::new();
    let mut params = MessageCreateParams::new(model, chat.iter().cloned(), MAX_TOKENS)
        .system([BetaTextBlockParam::new(rules()).cache_control(cached())])
        .cache_control(cached())
        .context_management(BetaContextManagementConfig::new().add_edit(BetaCompact20260112Edit::new().instructions(SUMMARY)))
        .add_beta("compact-2026-01-12");
    if tells_progress(model) {
        thinking = thinking.display(BetaThinkingDisplayMode::Updates);
        params = params.add_beta("thinking-display-updates-2026-08-18");
    }
    if has_stand_in(model) {
        params = params.fallbacks(BetaFallbacksParam::Default).add_beta("server-side-fallback-2026-07-01");
    }
    for tool in mcp::list() {
        let schema = BetaToolInputSchema::try_from(tool["inputSchema"].clone()).map_err(AppError::internal)?;
        let tool = BetaTool::new(tool["name"].as_str().unwrap_or_default(), schema).description(tool["description"].as_str().unwrap_or_default());
        params = params.add_tool(tool.eager_input_streaming(true));
    }
    Ok(params.thinking(thinking))
}

pub async fn talk(turn: &mut Turn<'_>, service: &Service, chat: &mut Vec<BetaMessageParam>) -> Result<()> {
    let client = client(service)?;
    chat.push(BetaMessageParam::user(turn.job.text.as_str()));
    loop {
        let mut stream = client.beta().messages().create_stream(request(&service.model, chat)?).accumulate().await.map_err(|e| problem(&e))?;
        while let Some(event) = stream.try_next().await.map_err(|e| interrupted(&e))? {
            if let Some(text) = event.text_delta() {
                turn.take(Step::Typing(text.into()))?;
            }
        }
        let message = stream.final_message().await.map_err(|e| interrupted(&e))?;
        turn.take(Step::Used(Used::from_claude_api(&serde_json::to_value(&message.usage).unwrap_or_default())))?;
        for step in said(&message, tells_progress(&service.model)) {
            turn.take(step)?;
        }
        match &message.stop_reason {
            Some(BetaStopReason::ToolUse) => {
                let mut results = Vec::new();
                for call in message.tool_uses() {
                    turn.take(Step::Uses { tool: call.name.clone(), label: label(&call.name, &call.input) })?;
                    results.push(BetaContentBlockParam::from(run(turn, call).await));
                }
                // both at once: a call without its result would spoil the chat if it is stopped here
                chat.push(send_back(message));
                chat.push(BetaMessageParam::user(results));
            }
            Some(BetaStopReason::EndTurn | BetaStopReason::StopSequence) => {
                if !message.text().trim().is_empty() {
                    chat.push(send_back(message));
                }
                turn.take(Step::Done)?;
                return Ok(());
            }
            Some(BetaStopReason::Refusal) => return Err(AppError::bad("Claude declined this request. Ask for it in another way, or choose another model.")),
            Some(BetaStopReason::MaxTokens) => return Err(AppError::internal("The answer got too long and was cut off. Ask for a smaller step.")),
            Some(BetaStopReason::ModelContextWindowExceeded) => return Err(AppError::bad("This chat got too long for Claude. Send your message again; it goes on from the project as it is now.")),
            other => return Err(AppError::internal(format!("Claude stopped early ({other:?}). Send your message again."))),
        }
    }
}

/// What the person sees of an answer: its texts and progress notes, in order.
fn said(message: &BetaMessage, progress: bool) -> Vec<Step> {
    let mut steps = Vec::new();
    for block in &message.content {
        match block {
            BetaContentBlock::Text(text) => steps.push(Step::Says(text.text.clone())),
            BetaContentBlock::Thinking(note) if progress => steps.push(Step::Says(note.thinking.clone())),
            // another Claude took over: only its answer counts
            _ if block.kind() == "fallback" => steps.clear(),
            _ => {}
        }
    }
    steps
}

/// The API takes a message back as it was, without empty texts and without what a declined attempt left behind.
fn send_back(mut message: BetaMessage) -> BetaMessageParam {
    let taken_over = message.content.iter().rposition(|b| b.kind() == "fallback").unwrap_or(0);
    let mut at = 0;
    message.content.retain(|block| {
        let left_behind = at < taken_over;
        at += 1;
        match block {
            BetaContentBlock::Text(text) => !text.text.is_empty(),
            BetaContentBlock::Thinking(_) | BetaContentBlock::RedactedThinking(_) | BetaContentBlock::ToolUse(_) => !left_behind,
            _ => true,
        }
    });
    message.into()
}

async fn run(turn: &Turn<'_>, call: &BetaToolUseBlock) -> BetaToolResultBlockParam {
    // the inputs arrive in pieces, so they may not be whole
    let Ok(input) = call.parse_input::<Map<String, Value>>() else {
        return call.error_result("These inputs are not valid JSON. Send the call again.");
    };
    match turn.agent.tools.call(&call.name, input.into()).await {
        Ok(content) => call.result(
            parts(content)
                .into_iter()
                .map(|part| match part {
                    Part::Text(text) => BetaToolResultBlockParamContentItem::from(text),
                    Part::Picture { kind, data } => match kind.as_str().try_into() {
                        Ok::<anthropic::types::beta::messages::BetaBase64ImageSourceMediaType, _>(kind) => BetaImageBlockParam::from_base64(data, kind).into(),
                        Err(_) => "A picture in a format Claude can't read".into(),
                    },
                })
                .collect::<Vec<_>>(),
        ),
        Err(e) => call.error_result(e.message),
    }
}
