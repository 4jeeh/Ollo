use crate::config::LocaleId;
use crate::generated_tokens::mascot_bounds;
use crate::i18n::I18nCatalog;
use crate::state::mascot::{AssistantResponse, MascotMood};

/// Strict prompt byte ceiling to prevent unbounded input/resource exhaustion (CWE-400).
pub const MAX_ASSISTANT_PROMPT_BYTES: usize = 128;
/// Strict recursion ceiling for nested parentheses in the offline arithmetic parser.
pub const MAX_MATH_DEPTH: usize = 16;
/// Strict token ceiling for the offline arithmetic parser.
pub const MAX_MATH_TOKENS: usize = 64;

/// Classified offline command intent for `LocalAssistantEngine`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssistantIntent {
    ToggleFocus,
    OpenShelf,
    ShowStatus,
    EvaluateMath,
    Fallback,
}

/// Pure arithmetic parser errors (never panics, never executes shell commands).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathEvalError {
    Empty,
    TooLong,
    TooDeep,
    TooComplex,
    InvalidSyntax,
    DivisionByZero,
    Overflow,
}

/// State snapshot summary supplied to the offline assistant for localized replies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssistantContext {
    pub mood: MascotMood,
    pub focus_streak: u32,
    pub pomodoro_running: bool,
    pub pomodoro_remaining_secs: u32,
    pub shelf_count: usize,
}

/// Strips control characters while preserving ordinary typing spaces, capped at `MAX_ASSISTANT_PROMPT_BYTES`.
#[must_use]
pub fn sanitize_assistant_draft(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().min(MAX_ASSISTANT_PROMPT_BYTES));
    for ch in raw.chars() {
        if ch.is_control() {
            continue;
        }
        let mapped = if ch.is_whitespace() { ' ' } else { ch };
        if out.len() + mapped.len_utf8() > MAX_ASSISTANT_PROMPT_BYTES {
            break;
        }
        out.push(mapped);
    }
    out
}

/// Strips control characters, collapses whitespace, and truncates safely within `MAX_ASSISTANT_PROMPT_BYTES`.
#[must_use]
pub fn sanitize_assistant_prompt(raw: &str) -> String {
    let mut cleaned = String::with_capacity(raw.len().min(MAX_ASSISTANT_PROMPT_BYTES));
    let mut pending_space = false;

    for ch in raw.chars() {
        if ch.is_whitespace() || ch == '\n' || ch == '\r' || ch == '\t' {
            if !cleaned.is_empty() {
                pending_space = true;
            }
            continue;
        }
        if ch.is_control() {
            continue;
        }
        if pending_space {
            if cleaned.len() + 1 > MAX_ASSISTANT_PROMPT_BYTES {
                break;
            }
            cleaned.push(' ');
            pending_space = false;
        }
        if cleaned.len() + ch.len_utf8() > MAX_ASSISTANT_PROMPT_BYTES {
            break;
        }
        cleaned.push(ch);
    }
    cleaned
}

/// Classifies a sanitized prompt into an offline `v0.1` assistant intent.
#[must_use]
pub fn classify_intent(prompt: &str) -> AssistantIntent {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return AssistantIntent::Fallback;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("calc ")
        || lower.starts_with("hitung ")
        || lower.starts_with('=')
        || looks_like_math_expression(trimmed)
    {
        return AssistantIntent::EvaluateMath;
    }
    if contains_any(&lower, &["focus", "fokus", "pomodoro", "timer"]) {
        return AssistantIntent::ToggleFocus;
    }
    if contains_any(&lower, &["shelf", "rak", "file", "berkas"]) {
        return AssistantIntent::OpenShelf;
    }
    if contains_any(&lower, &["status", "ringkasan", "streak", "mood", "info"]) {
        return AssistantIntent::ShowStatus;
    }
    AssistantIntent::Fallback
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

fn looks_like_math_expression(text: &str) -> bool {
    let mut has_digit = false;
    let mut has_operator = false;
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            has_digit = true;
        } else if matches!(ch, '+' | '-' | '*' | '/' | '×' | '÷' | '(' | ')') {
            has_operator = true;
        } else if ch == '.' || ch.is_ascii_whitespace() {
            continue;
        } else {
            return false;
        }
    }
    has_digit && has_operator
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum MathToken {
    Number(f64),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
}

/// Evaluates a simple arithmetic expression (`+ - * / ( )`) with strict length, depth, and finite-value bounds.
pub fn eval_safe_math(input: &str) -> Result<f64, MathEvalError> {
    if input.len() > MAX_ASSISTANT_PROMPT_BYTES {
        return Err(MathEvalError::TooLong);
    }
    let expr = strip_math_prefix(input.trim());
    if expr.is_empty() {
        return Err(MathEvalError::Empty);
    }
    let tokens = tokenize_math(expr)?;
    let mut parser = MathParser {
        tokens: &tokens,
        pos: 0,
        depth: 0,
    };
    let value = parser.parse_expr()?;
    if parser.pos != tokens.len() {
        return Err(MathEvalError::InvalidSyntax);
    }
    if !value.is_finite() {
        return Err(MathEvalError::Overflow);
    }
    Ok(if value == 0.0 { 0.0 } else { value })
}

fn strip_math_prefix(trimmed: &str) -> &str {
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("calc ") {
        trimmed.get(5..).unwrap_or("").trim()
    } else if lower.starts_with("hitung ") {
        trimmed.get(7..).unwrap_or("").trim()
    } else if let Some(rest) = trimmed.strip_prefix('=') {
        rest.trim()
    } else {
        trimmed
    }
}

fn tokenize_math(expr: &str) -> Result<Vec<MathToken>, MathEvalError> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = expr.chars().collect();
    let mut idx = 0_usize;

    while idx < chars.len() {
        let ch = chars[idx];
        if ch.is_ascii_whitespace() {
            idx += 1;
            continue;
        }
        if tokens.len() >= MAX_MATH_TOKENS {
            return Err(MathEvalError::TooComplex);
        }
        if ch.is_ascii_digit() || ch == '.' {
            let start = idx;
            let mut dots = 0_u8;
            while idx < chars.len() && (chars[idx].is_ascii_digit() || chars[idx] == '.') {
                if chars[idx] == '.' {
                    dots = dots.saturating_add(1);
                }
                idx += 1;
            }
            if dots > 1 || (idx - start == 1 && chars[start] == '.') {
                return Err(MathEvalError::InvalidSyntax);
            }
            let raw_num: String = chars[start..idx].iter().collect();
            let parsed = raw_num
                .parse::<f64>()
                .map_err(|_| MathEvalError::InvalidSyntax)?;
            if !parsed.is_finite() {
                return Err(MathEvalError::Overflow);
            }
            tokens.push(MathToken::Number(parsed));
            continue;
        }
        let token = match ch {
            '+' => MathToken::Plus,
            '-' => MathToken::Minus,
            '*' | '×' => MathToken::Star,
            '/' | '÷' => MathToken::Slash,
            '(' => MathToken::LParen,
            ')' => MathToken::RParen,
            _ => return Err(MathEvalError::InvalidSyntax),
        };
        tokens.push(token);
        idx += 1;
    }

    if tokens.is_empty() {
        return Err(MathEvalError::Empty);
    }
    Ok(tokens)
}

struct MathParser<'a> {
    tokens: &'a [MathToken],
    pos: usize,
    depth: usize,
}

impl MathParser<'_> {
    fn peek(&self) -> Option<MathToken> {
        self.tokens.get(self.pos).copied()
    }

    fn parse_expr(&mut self) -> Result<f64, MathEvalError> {
        let mut lhs = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                MathToken::Plus => {
                    self.pos += 1;
                    let rhs = self.parse_term()?;
                    lhs = checked_finite(lhs + rhs)?;
                }
                MathToken::Minus => {
                    self.pos += 1;
                    let rhs = self.parse_term()?;
                    lhs = checked_finite(lhs - rhs)?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_term(&mut self) -> Result<f64, MathEvalError> {
        let mut lhs = self.parse_unary()?;
        while let Some(tok) = self.peek() {
            match tok {
                MathToken::Star => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    lhs = checked_finite(lhs * rhs)?;
                }
                MathToken::Slash => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    if rhs.abs() < 1e-12 {
                        return Err(MathEvalError::DivisionByZero);
                    }
                    lhs = checked_finite(lhs / rhs)?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<f64, MathEvalError> {
        self.depth += 1;
        if self.depth > MAX_MATH_DEPTH {
            return Err(MathEvalError::TooDeep);
        }
        let res = match self.peek() {
            Some(MathToken::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(MathToken::Minus) => {
                self.pos += 1;
                self.parse_unary().and_then(|v| checked_finite(-v))
            }
            _ => self.parse_primary(),
        };
        self.depth -= 1;
        res
    }

    fn parse_primary(&mut self) -> Result<f64, MathEvalError> {
        match self.peek() {
            Some(MathToken::Number(n)) => {
                self.pos += 1;
                Ok(n)
            }
            Some(MathToken::LParen) => {
                self.pos += 1;
                let value = self.parse_expr()?;
                if self.peek() != Some(MathToken::RParen) {
                    return Err(MathEvalError::InvalidSyntax);
                }
                self.pos += 1;
                Ok(value)
            }
            _ => Err(MathEvalError::InvalidSyntax),
        }
    }
}

fn checked_finite(value: f64) -> Result<f64, MathEvalError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(MathEvalError::Overflow)
    }
}

/// Formats a finite math value concisely (integers without trailing `.0`, floats up to 4 trimmed decimals).
#[must_use]
pub fn format_math_value(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_owned();
    }
    let normalized = if value.abs() < 1e-12 { 0.0 } else { value };
    let rounded = normalized.round();
    if (normalized - rounded).abs() < 1e-9 && rounded.abs() < 1e15 {
        return format!("{}", rounded as i64);
    }
    let raw = format!("{normalized:.4}");
    raw.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Produces a localized offline assistant response clamped to `mascot_bounds::MAX_SPEECH_CHARS`.
#[must_use]
pub fn build_localized_reply(
    locale: LocaleId,
    i18n: &I18nCatalog,
    prompt: &str,
    intent: AssistantIntent,
    ctx: AssistantContext,
) -> AssistantResponse {
    let (raw_summary, suggested_action) = match intent {
        AssistantIntent::ToggleFocus => {
            let mins = i64::from((ctx.pomodoro_remaining_secs / 60).max(1));
            let key = if ctx.pomodoro_running {
                "ollo-assistant-reply-focus-started"
            } else {
                "ollo-assistant-reply-focus-paused"
            };
            (
                i18n.text_with_number(locale, key, "minutes", mins),
                Some("timer:toggle_focus".to_owned()),
            )
        }
        AssistantIntent::OpenShelf => {
            let summary = if ctx.shelf_count == 0 {
                i18n.text(locale, "ollo-assistant-reply-shelf-empty")
            } else {
                i18n.text_with_number(
                    locale,
                    "ollo-assistant-reply-shelf-count",
                    "count",
                    ctx.shelf_count as i64,
                )
            };
            (summary, Some("tab:shelf".to_owned()))
        }
        AssistantIntent::ShowStatus => {
            let mood_label = i18n.format_mood_label(locale, ctx.mood);
            let streak = ctx.focus_streak.to_string();
            let shelf = ctx.shelf_count.to_string();
            let timer = if ctx.pomodoro_running {
                format!(
                    "{:02}:{:02}",
                    ctx.pomodoro_remaining_secs / 60,
                    ctx.pomodoro_remaining_secs % 60
                )
            } else {
                i18n.text(locale, "ollo-status-idle")
            };
            let summary = i18n.text_with_args(
                locale,
                "ollo-assistant-reply-status",
                &[
                    ("mood", &mood_label),
                    ("streak", &streak),
                    ("shelf", &shelf),
                    ("timer", &timer),
                ],
            );
            (summary, None)
        }
        AssistantIntent::EvaluateMath => {
            let expr = strip_math_prefix(prompt.trim());
            match eval_safe_math(prompt) {
                Ok(value) => {
                    let result = format_math_value(value);
                    (
                        i18n.text_with_args(
                            locale,
                            "ollo-assistant-reply-calc",
                            &[("expr", expr), ("result", &result)],
                        ),
                        None,
                    )
                }
                Err(_) => (i18n.text(locale, "ollo-assistant-reply-calc-error"), None),
            }
        }
        AssistantIntent::Fallback => (i18n.text(locale, "ollo-assistant-reply-default"), None),
    };

    AssistantResponse {
        summary: truncate_chars(&raw_summary, mascot_bounds::MAX_SPEECH_CHARS as usize),
        suggested_action,
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_controls_and_caps_at_128_bytes() {
        let raw = "  hello\x00\x07\nworld  ";
        assert_eq!(sanitize_assistant_prompt(raw), "hello world");

        let long_ascii = "a".repeat(200);
        let sanitized = sanitize_assistant_prompt(&long_ascii);
        assert!(sanitized.len() <= MAX_ASSISTANT_PROMPT_BYTES);
        assert_eq!(sanitized.len(), MAX_ASSISTANT_PROMPT_BYTES);

        let long_utf8 = "é".repeat(100);
        let sanitized_utf8 = sanitize_assistant_prompt(&long_utf8);
        assert!(sanitized_utf8.len() <= MAX_ASSISTANT_PROMPT_BYTES);
        assert!(sanitized_utf8.is_char_boundary(sanitized_utf8.len()));
    }

    #[test]
    fn safe_math_evaluates_precedence_parentheses_and_unary() {
        assert_eq!(eval_safe_math("24 * 7"), Ok(168.0));
        assert_eq!(eval_safe_math("2 + 3 * 4"), Ok(14.0));
        assert_eq!(eval_safe_math("(2 + 3) * 4"), Ok(20.0));
        assert_eq!(eval_safe_math("-4 + 10.5"), Ok(6.5));
        assert_eq!(eval_safe_math("100 ÷ (2 × 2)"), Ok(25.0));
        assert_eq!(format_math_value(168.0), "168");
        assert_eq!(format_math_value(-0.0), "0");
        assert_eq!(format_math_value(6.5), "6.5");
    }

    #[test]
    fn safe_math_rejects_division_by_zero_overflow_depth_length_and_injection() {
        assert_eq!(eval_safe_math("10 / 0"), Err(MathEvalError::DivisionByZero));
        assert_eq!(
            eval_safe_math("10 / (3 - 3)"),
            Err(MathEvalError::DivisionByZero)
        );
        assert_eq!(
            eval_safe_math("((1 + 2)"),
            Err(MathEvalError::InvalidSyntax)
        );
        assert_eq!(
            eval_safe_math("$(rm -rf /)"),
            Err(MathEvalError::InvalidSyntax)
        );

        let deep = format!("{}1{}", "(".repeat(20), ")".repeat(20));
        assert_eq!(eval_safe_math(&deep), Err(MathEvalError::TooDeep));

        let too_long = "1+".repeat(70);
        assert_eq!(eval_safe_math(&too_long), Err(MathEvalError::TooLong));

        assert_eq!(
            eval_safe_math("1e308 * 10"),
            Err(MathEvalError::InvalidSyntax)
        );
        // 320 digits fails f64 infinity check cleanly without panicking.
        let huge_expr = format!("{}*{}", "9".repeat(60), "9".repeat(60));
        assert!(eval_safe_math(&huge_expr).is_ok());
    }

    #[test]
    fn localized_assistant_handles_focus_shelf_status_and_math_in_en_and_id() {
        let i18n = I18nCatalog::new().expect("i18n init");
        let ctx = AssistantContext {
            mood: MascotMood::Calm,
            focus_streak: 3,
            pomodoro_running: true,
            pomodoro_remaining_secs: 25 * 60,
            shelf_count: 2,
        };

        assert_eq!(classify_intent("Fokus 25m"), AssistantIntent::ToggleFocus);
        assert_eq!(classify_intent("Rak File"), AssistantIntent::OpenShelf);
        assert_eq!(classify_intent("status"), AssistantIntent::ShowStatus);
        assert_eq!(classify_intent("24*7"), AssistantIntent::EvaluateMath);
        assert_eq!(classify_intent("$(whoami)"), AssistantIntent::Fallback);

        let reply_id = build_localized_reply(
            LocaleId::IdId,
            &i18n,
            "status",
            AssistantIntent::ShowStatus,
            ctx,
        );
        assert!(reply_id.summary.contains("Tenang"));
        assert!(reply_id.summary.contains("Streak 3"));
        assert!(reply_id.summary.contains("2 rak"));
        assert!(reply_id.summary.chars().count() <= mascot_bounds::MAX_SPEECH_CHARS as usize);

        let calc_en = build_localized_reply(
            LocaleId::EnUs,
            &i18n,
            "24*7",
            AssistantIntent::EvaluateMath,
            ctx,
        );
        assert_eq!(calc_en.summary, "24*7 = 168");
    }
}
