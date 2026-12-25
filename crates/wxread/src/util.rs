pub fn effective_limit_all(all: bool, limit: usize) -> usize {
    if all {
        wx_db::MAX_QUERY_LIMIT
    } else {
        wx_db::effective_limit(limit)
    }
}
