use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

mod cmd;
pub(crate) mod contact_id;
mod output;
pub(crate) mod schema;
pub(crate) mod settings;
mod util;
pub(crate) mod visibility_projection;

#[derive(Parser)]
#[command(
    name = "wxread-offline",
    version = "0.2.0-offline (v0.2.0 11e8bd7)",
    about = "Offline-only reader for user-supplied compatible data. No account discovery or network access."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show info about a database file
    Info {
        /// Path to a WeChat database file
        db_file: PathBuf,
    },
    /// Query recent sessions (conversations)
    Sessions {
        /// Offline account copy containing db_storage
        #[arg(short, long)]
        data_dir: PathBuf,
        /// Existing 32-byte key in hex; required for encrypted copies
        #[arg(short, long)]
        key: Option<String>,
        /// Maximum number of results (overridden by --all)
        #[arg(long, default_value = "20")]
        limit: usize,
        /// Pagination offset
        #[arg(long, default_value = "0")]
        offset: usize,
        /// Sort order
        #[arg(long, default_value = "desc", value_enum)]
        order: SortOrderArg,
        /// Return up to 20,000 results (overrides --limit)
        #[arg(long)]
        all: bool,
        /// Output format
        #[arg(long, default_value = "text", value_enum)]
        format: OutputFormat,
        /// Show hidden contacts (bypass contact hiding rules)
        #[arg(long)]
        show_hidden: bool,
    },
    /// Search contacts by name, wxid, phone, labels, or other fields
    Contacts {
        /// Offline account copy containing db_storage
        #[arg(short, long)]
        data_dir: PathBuf,
        /// Existing 32-byte key in hex; required for encrypted copies
        #[arg(short, long)]
        key: Option<String>,
        /// Search keyword (matches name, wxid, phone, labels, memo, signature, region)
        #[arg(long)]
        search: Option<String>,
        /// Maximum number of results (overridden by --all)
        #[arg(long, default_value = "50")]
        limit: usize,
        /// Pagination offset
        #[arg(long, default_value = "0")]
        offset: usize,
        /// Return up to 20,000 results (overrides --limit)
        #[arg(long)]
        all: bool,
        /// Output format
        #[arg(long, default_value = "text", value_enum)]
        format: OutputFormat,
        /// Show hidden contacts (bypass contact hiding rules)
        #[arg(long)]
        show_hidden: bool,
    },
    /// Query chat messages for a contact or group
    Query {
        /// Contact name, wxid, or chatroom ID
        contact: String,
        /// Offline account copy containing db_storage
        #[arg(short, long)]
        data_dir: PathBuf,
        /// Existing 32-byte key in hex; required for encrypted copies
        #[arg(short, long)]
        key: Option<String>,
        /// Start time (Unix seconds)
        #[arg(long, conflicts_with_all = ["around_sort_seq", "around_server_id", "after_sort_seq"])]
        since: Option<i64>,
        /// End time (Unix seconds)
        #[arg(long, conflicts_with_all = ["around_sort_seq", "around_server_id", "after_sort_seq"])]
        until: Option<i64>,
        /// Message type filter (text/image/voice/video/emoji/app/system/revoke or numeric, e.g. 49)
        #[arg(long = "type")]
        msg_type: Option<String>,
        /// Maximum number of results (overridden by --all)
        #[arg(long, default_value = "50")]
        limit: usize,
        /// Pagination offset
        #[arg(long, default_value = "0")]
        offset: usize,
        /// Sort order
        #[arg(long, default_value = "desc", value_enum)]
        order: SortOrderArg,
        /// Return up to 20,000 results (overrides --limit)
        #[arg(long, conflicts_with_all = ["around_sort_seq", "around_server_id", "after_sort_seq"])]
        all: bool,
        /// Output format
        #[arg(long, default_value = "text", value_enum)]
        format: OutputFormat,
        /// Show N messages before and after this sort_seq
        #[arg(long, conflicts_with_all = ["since", "until", "all", "around_server_id", "after_sort_seq"])]
        around_sort_seq: Option<i64>,
        /// Show N messages before and after the message with this server_id
        #[arg(long, conflicts_with_all = ["since", "until", "all", "around_sort_seq", "after_sort_seq"])]
        around_server_id: Option<i64>,
        /// Context window size (messages before/after --around-*, default 50)
        #[arg(long)]
        context: Option<usize>,
        /// Return messages after this sort_seq (incremental pull, ASC order)
        #[arg(long, conflicts_with_all = ["since", "until", "all", "around_sort_seq", "around_server_id"])]
        after_sort_seq: Option<i64>,
        /// Show hidden contacts (bypass contact hiding rules)
        #[arg(long)]
        show_hidden: bool,
    },
    /// Full-text search across all conversations
    Search {
        /// Search keyword
        keyword: String,
        /// Offline account copy containing db_storage
        #[arg(short, long)]
        data_dir: PathBuf,
        /// Existing 32-byte key in hex; required for encrypted copies
        #[arg(short, long)]
        key: Option<String>,
        /// Maximum number of results (overridden by --all)
        #[arg(long, default_value = "20")]
        limit: usize,
        /// Pagination offset
        #[arg(long, default_value = "0")]
        offset: usize,
        /// Return up to 20,000 results (overrides --limit)
        #[arg(long)]
        all: bool,
        /// Output format
        #[arg(long, default_value = "text", value_enum)]
        format: OutputFormat,
    },
    /// Parse every item of a merged forwarded record (合并转发) from saved query JSON
    Forward {
        /// Saved `query --format json` output containing the record
        #[arg(long)]
        results: PathBuf,
        /// Zero-based index of the record within `items`
        #[arg(long)]
        index: usize,
    },
    /// Show platform status and managed paths
    Status,
    /// Show offline configuration paths
    Paths {
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
    /// Query decrypted WeChat databases (dev/debug tool)
    #[command(name = "db-dev", hide = true)]
    DbDev {
        /// Path to decrypted db_storage directory (containing contact/, session/, message/)
        #[arg(long)]
        path: PathBuf,

        #[command(subcommand)]
        action: DbDevAction,
    },
}

#[derive(Subcommand)]
pub enum DbDevAction {
    /// Query contacts
    Contacts {
        /// Search keyword (matches userName, alias, remark, nickName, description, phone, labels, signature, region)
        #[arg(long)]
        keyword: Option<String>,
        /// Maximum number of results (default: 1000, max: 20000)
        #[arg(long, default_value = "0")]
        limit: usize,
        /// Pagination offset
        #[arg(long, default_value = "0")]
        offset: usize,
    },
    /// Query recent sessions (conversations)
    Sessions {
        /// Maximum number of results
        #[arg(long, default_value = "0")]
        limit: usize,
        /// Pagination offset
        #[arg(long, default_value = "0")]
        offset: usize,
    },
    /// Query messages for a specific conversation
    Messages {
        /// Talker wxid or chatroom ID
        #[arg(long)]
        talker: String,
        /// Start time filter (Unix seconds, inclusive)
        #[arg(long)]
        start: Option<i64>,
        /// End time filter (Unix seconds, inclusive)
        #[arg(long)]
        end: Option<i64>,
        /// Content keyword filter (case-insensitive)
        #[arg(long)]
        keyword: Option<String>,
        /// Maximum number of results
        #[arg(long, default_value = "0")]
        limit: usize,
        /// Pagination offset
        #[arg(long, default_value = "0")]
        offset: usize,
    },
    /// Query chatrooms (group chats)
    Chatrooms {
        /// Filter by specific chatroom username
        #[arg(long)]
        username: Option<String>,
        /// Maximum number of results
        #[arg(long, default_value = "0")]
        limit: usize,
        /// Pagination offset
        #[arg(long, default_value = "0")]
        offset: usize,
    },
}

#[derive(Clone, Debug, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Clone, ValueEnum)]
pub enum SortOrderArg {
    Asc,
    Desc,
}

impl From<SortOrderArg> for wx_db::SortOrder {
    fn from(v: SortOrderArg) -> Self {
        match v {
            SortOrderArg::Asc => wx_db::SortOrder::Asc,
            SortOrderArg::Desc => wx_db::SortOrder::Desc,
        }
    }
}

fn main() {
    let result = match Cli::parse().command {
        Commands::Info { db_file } => cmd::info::cmd_info(&db_file),
        Commands::Sessions {
            data_dir,
            key,
            limit,
            offset,
            order,
            all,
            format,
            show_hidden,
        } => cmd::sessions::cmd_sessions(
            data_dir,
            key,
            limit,
            offset,
            order,
            all,
            format,
            show_hidden,
        ),
        Commands::Contacts {
            data_dir,
            key,
            search,
            limit,
            offset,
            all,
            format,
            show_hidden,
        } => cmd::contacts::cmd_contacts(
            data_dir,
            key,
            search,
            limit,
            offset,
            all,
            format,
            show_hidden,
        ),
        Commands::Query {
            contact,
            data_dir,
            key,
            since,
            until,
            msg_type,
            limit,
            offset,
            order,
            all,
            format,
            around_sort_seq,
            around_server_id,
            context,
            after_sort_seq,
            show_hidden,
        } => cmd::query::cmd_query(
            &contact,
            data_dir,
            key,
            since,
            until,
            msg_type,
            limit,
            offset,
            order,
            all,
            format,
            around_sort_seq,
            around_server_id,
            context,
            after_sort_seq,
            show_hidden,
        ),
        Commands::Search {
            keyword,
            data_dir,
            key,
            limit,
            offset,
            all,
            format,
        } => cmd::search::cmd_search(&keyword, data_dir, key, limit, offset, all, format),
        Commands::Forward { results, index } => cmd::record::cmd_forward(&results, index),
        Commands::Status => cmd::status::cmd_status(),
        Commands::Paths { json } => cmd::paths::cmd_paths(json),
        Commands::DbDev { path, action } => cmd::db_dev::cmd_db_dev(&path, action),
    };

    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
