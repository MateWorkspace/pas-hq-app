use sqlx::{Postgres, QueryBuilder};

use crate::domain::contracts::repository::Pagination;

pub(crate) fn push_name_contains(
    query: &mut QueryBuilder<Postgres>,
    column: &'static str,
    value: &str,
) {
    query
        .push(" AND ")
        .push(column)
        .push(" ILIKE ")
        .push_bind(contains_pattern(value))
        .push(" ESCAPE '\\'");
}

/// `AND (a ILIKE ? OR b ILIKE ? ...)` for one term matched against several columns.
///
/// The search box is one field that accepts a model name or a scanned code, so the
/// filter is one term over three columns. The `AND` is inside the group, so adding a
/// filter never changes how the others combine.
pub(crate) fn push_name_contains_any(
    query: &mut QueryBuilder<Postgres>,
    columns: &[&'static str],
    value: &str,
) {
    if columns.is_empty() {
        return;
    }

    query.push(" AND (");
    for (index, column) in columns.iter().enumerate() {
        if index > 0 {
            query.push(" OR ");
        }
        query
            .push(*column)
            .push(" ILIKE ")
            .push_bind(contains_pattern(value))
            .push(" ESCAPE '\\'");
    }
    query.push(")");
}

pub(crate) fn push_pagination(query: &mut QueryBuilder<Postgres>, pagination: Pagination) {
    query
        .push(" LIMIT ")
        .push_bind(i64::from(pagination.limit))
        .push(" OFFSET ")
        .push_bind(i64::from(pagination.offset));
}

fn contains_pattern(value: &str) -> String {
    let mut pattern = String::with_capacity(value.len() + 2);
    pattern.push('%');
    for character in value.chars() {
        if matches!(character, '\\' | '%' | '_') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

/// Decode the single `COUNT(*)` column of a count query.
///
/// `COUNT` is `i64` in PostgreSQL and cannot be negative, so a clamp is enough to
/// keep the total safe to expose as `u64`.
pub(crate) fn count_total(row: &sqlx::postgres::PgRow) -> Result<u64, sqlx::Error> {
    use sqlx::Row;
    let total: i64 = row.try_get(0)?;
    Ok(total.max(0) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_like_metacharacters() {
        assert_eq!(contains_pattern("plain"), "%plain%");
        assert_eq!(contains_pattern("100%_done\\"), "%100\\%\\_done\\\\%");
    }
}
