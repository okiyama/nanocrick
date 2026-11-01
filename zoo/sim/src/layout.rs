//! The layout listing as JSON (`nc-zoo layout-json`, `nz_layout_json`).

/// The rows of `nc_abi::layout_listing()` as a JSON array of `{"record","field","offset","size"}`.
// @spec NC-ZOO-VIEW-006, NC-ZOO-ABI-005
pub fn layout_json() -> String {
    let rows: Vec<String> = nc_abi::layout_listing()
        .iter()
        .map(|(record, field, offset, size)| format!("{{\"record\":\"{record}\",\"field\":\"{field}\",\"offset\":{offset},\"size\":{size}}}"))
        .collect();
    format!("[{}]", rows.join(","))
}
