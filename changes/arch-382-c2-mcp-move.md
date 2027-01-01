Changed

- Move `mcp_tools.rs`, `mcp_dispatch.rs`, `SHARED_MCP_TOOLS`, `is_read_only_mcp_tool`, `SseFrame`, `parse_sse_frame`, and `encode_path_segment` out of `honk-adapter` into `honk-mcp`, wire `honk-native-api`'s optional `mcp = ["dep:honk-mcp"]` feature, and reconcile all 43 shared MCP tool definitions 1:1 with zero drift (#382 C2).
