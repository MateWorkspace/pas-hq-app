/// Offset pagination requested by a caller.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Page {
    pub limit: u32,
    pub offset: u32,
}

/// One page of results, plus how many rows the filter matches in total.
///
/// The total comes from the same `WHERE` clause as the page, so a caller can
/// compute the page count without a second request and without the two
/// disagreeing when a row is written between them.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PageSlice<T> {
    pub items: Vec<T>,
    pub total: u64,
}

impl<T> PageSlice<T> {
    pub fn new(items: Vec<T>, total: u64) -> Self {
        Self { items, total }
    }

    /// A slice built from rows that carry no count of their own, for callers that
    /// only need the items (a full list, an internal lookup).
    pub fn of(items: Vec<T>) -> Self {
        let total = items.len() as u64;
        Self { items, total }
    }
}
