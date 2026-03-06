use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use chrono::Utc;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::model::{CallToolResult, Content, ServerCapabilities, ServerInfo};
use rmcp::{tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SequentialThinkingInput {
    pub thought: String,
    pub next_thought_needed: bool,
    pub thought_number: u32,
    pub total_thoughts: u32,
    #[serde(default)]
    pub is_revision: Option<bool>,
    #[serde(default)]
    pub revises_thought: Option<u32>,
    #[serde(default)]
    pub branch_from_thought: Option<u32>,
    #[serde(default)]
    pub branch_id: Option<String>,
    #[serde(default)]
    pub needs_more_thoughts: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SequentialThinkingOutput {
    pub thought_number: u32,
    pub total_thoughts: u32,
    pub next_thought_needed: bool,
    pub branches: Vec<String>,
    pub thought_history_length: usize,
    pub session_id: String,
    pub timestamp: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GetStateInput {
    #[serde(default)]
    pub include_thoughts: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ThoughtEntry {
    pub thought: String,
    pub thought_number: u32,
    pub total_thoughts: u32,
    pub next_thought_needed: bool,
    pub is_revision: bool,
    pub revises_thought: Option<u32>,
    pub branch_from_thought: Option<u32>,
    pub branch_id: Option<String>,
    pub needs_more_thoughts: bool,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StateOutput {
    pub session_id: String,
    pub thought_count: usize,
    pub latest_thought_number: Option<u32>,
    pub latest_total_thoughts: Option<u32>,
    pub active_branches: Vec<String>,
    pub include_thoughts: bool,
    pub thoughts: Option<Vec<ThoughtEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResetOutput {
    pub previous_session_id: String,
    pub new_session_id: String,
    pub cleared_thoughts: usize,
    pub reset_at: String,
}

#[derive(Debug, Default)]
struct ThinkingState {
    session_id: String,
    thoughts: Vec<ThoughtEntry>,
}

impl ThinkingState {
    fn new() -> Self {
        Self {
            session_id: uuid::Uuid::new_v4().to_string(),
            thoughts: Vec::new(),
        }
    }

    fn branches(&self) -> Vec<String> {
        let mut branches = BTreeSet::new();
        for t in &self.thoughts {
            if let Some(branch_id) = &t.branch_id {
                branches.insert(branch_id.clone());
            }
        }
        branches.into_iter().collect()
    }

    fn reset(&mut self) -> ResetOutput {
        let previous_session_id = self.session_id.clone();
        let cleared_thoughts = self.thoughts.len();
        self.session_id = uuid::Uuid::new_v4().to_string();
        self.thoughts.clear();

        ResetOutput {
            previous_session_id,
            new_session_id: self.session_id.clone(),
            cleared_thoughts,
            reset_at: Utc::now().to_rfc3339(),
        }
    }
}

#[derive(Clone)]
pub struct AltiusServer {
    state: Arc<Mutex<ThinkingState>>,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl AltiusServer {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(ThinkingState::new())),
            tool_router: Self::tool_router(),
        }
    }

    fn validate_input(
        &self,
        input: &SequentialThinkingInput,
        existing_count: usize,
    ) -> Result<Vec<String>, String> {
        let mut warnings = Vec::new();

        if input.thought.trim().is_empty() {
            return Err("`thought` must not be empty".to_string());
        }

        if input.thought_number == 0 || input.total_thoughts == 0 {
            return Err("`thoughtNumber` and `totalThoughts` must be >= 1".to_string());
        }

        if input.thought_number > input.total_thoughts {
            warnings.push(
                "`thoughtNumber` is greater than `totalThoughts`; allowing dynamic expansion"
                    .to_string(),
            );
        }

        if input.is_revision.unwrap_or(false) && input.revises_thought.is_none() {
            return Err("`revisesThought` is required when `isRevision` is true".to_string());
        }

        if let Some(revises) = input.revises_thought {
            if revises == 0 {
                return Err("`revisesThought` must be >= 1".to_string());
            }
            if revises as usize > existing_count + 1 {
                warnings.push(
                    "`revisesThought` refers to a future thought index; verify ordering"
                        .to_string(),
                );
            }
        }

        if let Some(branch_from) = input.branch_from_thought {
            if branch_from == 0 {
                return Err("`branchFromThought` must be >= 1".to_string());
            }
            if branch_from as usize > existing_count + 1 {
                warnings.push(
                    "`branchFromThought` refers to a future thought index; verify branching point"
                        .to_string(),
                );
            }
        }

        Ok(warnings)
    }

    #[tool(
        description = "Dynamic and reflective step-by-step thinking with revision and branching support."
    )]
    async fn sequentialthinking(
        &self,
        params: Parameters<SequentialThinkingInput>,
    ) -> Result<Json<SequentialThinkingOutput>, McpError> {
        let input = params.0;
        let mut state = self.state.lock().await;

        let mut warnings = self
            .validate_input(&input, state.thoughts.len())
            .map_err(|e| McpError::invalid_params(e, None))?;

        if input.needs_more_thoughts.unwrap_or(false) && !input.next_thought_needed {
            warnings.push(
                "`needsMoreThoughts` is true while `nextThoughtNeeded` is false; prioritizing continuation hint"
                    .to_string(),
            );
        }

        let entry = ThoughtEntry {
            thought: input.thought,
            thought_number: input.thought_number,
            total_thoughts: input.total_thoughts,
            next_thought_needed: input.next_thought_needed,
            is_revision: input.is_revision.unwrap_or(false),
            revises_thought: input.revises_thought,
            branch_from_thought: input.branch_from_thought,
            branch_id: input.branch_id,
            needs_more_thoughts: input.needs_more_thoughts.unwrap_or(false),
            timestamp: Utc::now().to_rfc3339(),
        };

        state.thoughts.push(entry.clone());

        Ok(Json(SequentialThinkingOutput {
            thought_number: entry.thought_number,
            total_thoughts: entry.total_thoughts,
            next_thought_needed: entry.next_thought_needed,
            branches: state.branches(),
            thought_history_length: state.thoughts.len(),
            session_id: state.session_id.clone(),
            timestamp: entry.timestamp.clone(),
            warnings,
        }))
    }

    #[tool(
        description = "Get current sequential-thinking session state and optional thought history."
    )]
    async fn sequentialthinking_get_state(
        &self,
        params: Parameters<GetStateInput>,
    ) -> Result<Json<StateOutput>, McpError> {
        let include = params.0.include_thoughts.unwrap_or(false);
        let state = self.state.lock().await;

        let latest = state.thoughts.last();

        Ok(Json(StateOutput {
            session_id: state.session_id.clone(),
            thought_count: state.thoughts.len(),
            latest_thought_number: latest.map(|t| t.thought_number),
            latest_total_thoughts: latest.map(|t| t.total_thoughts),
            active_branches: state.branches(),
            include_thoughts: include,
            thoughts: if include {
                Some(state.thoughts.clone())
            } else {
                None
            },
        }))
    }

    #[tool(description = "Reset current sequential-thinking session and start a fresh one.")]
    async fn sequentialthinking_reset(&self) -> Result<Json<ResetOutput>, McpError> {
        let mut state = self.state.lock().await;
        Ok(Json(state.reset()))
    }

    #[tool(description = "Health probe for the server and active session.")]
    async fn sequentialthinking_health(&self) -> Result<CallToolResult, McpError> {
        let state = self.state.lock().await;
        let summary = serde_json::to_string_pretty(&HashMap::from([
            ("name", "altius-mcp".to_string()),
            ("status", "ok".to_string()),
            ("sessionId", state.session_id.clone()),
            ("thoughtCount", state.thoughts.len().to_string()),
        ]))
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(summary)]))
    }
}

#[tool_handler]
impl ServerHandler for AltiusServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some(
                "Altius MCP server with enhanced sequential thinking tools".to_string(),
            ),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}
