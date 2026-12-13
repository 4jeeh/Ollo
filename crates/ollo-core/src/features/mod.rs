pub mod assistant;
pub mod clipboard;
pub mod lyrics;
pub mod notes;
pub mod shelf;
pub mod storage;
pub mod timer;
pub mod weather;

pub use assistant::{
    AssistantContext, AssistantIntent, MAX_ASSISTANT_PROMPT_BYTES, MAX_MATH_DEPTH, MathEvalError,
    build_localized_reply, classify_intent, eval_safe_math, format_math_value,
    sanitize_assistant_draft, sanitize_assistant_prompt,
};
pub use clipboard::{
    ClipboardEntry, ClipboardHistory, MAX_CLIPBOARD_ENTRY_BYTES, MAX_CLIPBOARD_ITEMS,
    is_sensitive_clipboard_text,
};
pub use lyrics::{
    DEFAULT_LRC_CACHE_CAPACITY, LRCLIB_API_GET_URL, LRCLIB_MAX_RESPONSE_BYTES, LRCLIB_TIMEOUT_MS,
    LrcCache, LrcLine, LrcQuery, LrcTrack, LyricsDocument, percent_encode_query_component,
};
pub use notes::{MAX_NOTES_BYTES, NotesStore, normalize_notes_text};
pub use shelf::{
    MAX_SHELF_FILE_BYTES, MAX_SHELF_ITEMS, ShelfEntry, ShelfStore, format_bytes_compact,
    sanitize_shelf_filename,
};
pub use storage::{
    copy_into_shelf_sandbox, load_config_or_default, load_notes_or_empty,
    remove_from_shelf_sandbox, save_config_atomic, save_notes_atomic, write_bytes_atomic,
};
pub use timer::{PomodoroPhase, PomodoroState};
pub use weather::{WeatherCondition, WeatherSnapshot};
