use serde_json::Value;

pub(super) fn list_tools_json() -> Vec<Value> {
    honk_adapter::mcp_tools::shared_tool_specs_json(false)
}
