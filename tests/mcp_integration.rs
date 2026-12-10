use serde_json::{Value, json};
use std::{
    error::Error,
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};
use uuid::Uuid;

struct McpClient {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl McpClient {
    fn start(database_url: &str, agent_id: &str) -> Result<Self, Box<dyn Error>> {
        let mut child = Command::new(env!("CARGO_BIN_EXE_knowx"))
            .arg("serve")
            .env("DATABASE_URL", database_url)
            .env("KNOWX_AGENT_ID", agent_id)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let stdin = child.stdin.take().ok_or("missing child stdin")?;
        let stdout = child.stdout.take().ok_or("missing child stdout")?;
        let mut client = Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            next_id: 1,
        };
        let initialized = client.request(
            "initialize",
            json!({
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": {"name": "knowx-integration-test", "version": "0.1.0"}
            }),
        )?;
        assert!(initialized["result"]["capabilities"]["tools"].is_object());
        client.send(json!({"jsonrpc":"2.0", "method":"notifications/initialized"}))?;
        Ok(client)
    }

    fn send(&mut self, message: Value) -> Result<(), Box<dyn Error>> {
        writeln!(self.stdin, "{message}")?;
        self.stdin.flush()?;
        Ok(())
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, Box<dyn Error>> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({"jsonrpc":"2.0", "id":id, "method":method, "params":params}))?;
        loop {
            let mut line = String::new();
            if self.stdout.read_line(&mut line)? == 0 {
                return Err("MCP server closed before responding".into());
            }
            let message: Value = serde_json::from_str(&line)?;
            if message["id"] == id {
                return Ok(message);
            }
        }
    }

    fn call(&mut self, name: &str, arguments: Value) -> Result<Value, Box<dyn Error>> {
        self.request("tools/call", json!({"name":name, "arguments":arguments}))
    }
}

impl Drop for McpClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
#[ignore = "requires KNOWX_TEST_DATABASE_URL for an isolated disposable PostgreSQL database"]
fn postgres_mcp_round_trip_and_restart() -> Result<(), Box<dyn Error>> {
    let url = std::env::var("KNOWX_TEST_DATABASE_URL")?;
    let runtime_url = std::env::var("KNOWX_TEST_RUNTIME_URL").unwrap_or_else(|_| url.clone());
    for _ in 0..2 {
        let status = Command::new(env!("CARGO_BIN_EXE_knowx"))
            .arg("migrate")
            .env("MIGRATION_DATABASE_URL", &url)
            .status()?;
        assert!(status.success(), "migration failed");
    }

    let mut first = McpClient::start(&runtime_url, "codex")?;
    let tools = first.request("tools/list", json!({}))?;
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .ok_or("missing tool list")?
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert_eq!(names.len(), 3);
    for name in ["create_document", "get_document", "list_documents"] {
        assert!(names.contains(&name));
    }
    for tool in tools["result"]["tools"].as_array().ok_or("missing tools")? {
        assert_eq!(tool["inputSchema"]["type"], "object");
    }

    let invalid = first.call("create_document", json!({"title":" ","content":"# text"}))?;
    assert_eq!(invalid["result"]["isError"], true);
    assert_eq!(
        invalid["result"]["structuredContent"]["code"],
        "invalid_input"
    );

    let title = format!("Integration test {}", Uuid::new_v4());
    let created = first.call(
        "create_document",
        json!({"title":title,"content":"# Stored markdown\n\nTest body."}),
    )?;
    assert_eq!(created["result"]["isError"], false);
    let document = &created["result"]["structuredContent"];
    let id = document["id"]
        .as_str()
        .ok_or("missing document id")?
        .to_owned();
    assert!(Uuid::parse_str(&id).is_ok());
    assert_eq!(document["agent_id"], "codex");
    assert_eq!(document["title"], title);
    assert!(
        document["created_at"]
            .as_str()
            .is_some_and(|value| value.ends_with('Z'))
    );

    let fetched = first.call("get_document", json!({"id":id}))?;
    assert_eq!(
        fetched["result"]["structuredContent"]["content"],
        "# Stored markdown\n\nTest body."
    );

    let missing = first.call("get_document", json!({"id":Uuid::new_v4().to_string()}))?;
    assert_eq!(missing["result"]["isError"], true);
    assert_eq!(missing["result"]["structuredContent"]["code"], "not_found");
    let invalid_id = first.call("get_document", json!({"id":"not-a-uuid"}))?;
    assert_eq!(
        invalid_id["result"]["structuredContent"]["code"],
        "invalid_input"
    );

    let page = first.call("list_documents", json!({"limit":1,"offset":0}))?;
    assert_eq!(
        page["result"]["structuredContent"]["documents"][0]["id"],
        id
    );
    assert_eq!(page["result"]["structuredContent"]["limit"], 1);

    let invalid_page = first.call("list_documents", json!({"limit":101}))?;
    assert_eq!(
        invalid_page["result"]["structuredContent"]["code"],
        "invalid_input"
    );
    let mut second = McpClient::start(&runtime_url, "hermes")?;
    let persisted = second.call("get_document", json!({"id":id}))?;
    assert_eq!(persisted["result"]["structuredContent"]["title"], title);
    assert_eq!(
        persisted["result"]["structuredContent"]["agent_id"],
        "codex"
    );
    let other = second.call(
        "create_document",
        json!({"title":"Second client","content":"# Another"}),
    )?;
    assert_eq!(other["result"]["structuredContent"]["agent_id"], "hermes");
    let first_page = second.call("list_documents", json!({"limit":1,"offset":0}))?;
    assert_eq!(first_page["result"]["structuredContent"]["has_more"], true);
    let next_page = second.call("list_documents", json!({"limit":1,"offset":1}))?;
    assert_eq!(
        next_page["result"]["structuredContent"]["documents"][0]["id"],
        id
    );
    drop(first);
    drop(second);

    let mut restarted = McpClient::start(&runtime_url, "claude-code")?;
    let persisted = restarted.call("get_document", json!({"id":id}))?;
    assert_eq!(persisted["result"]["structuredContent"]["title"], title);
    Ok(())
}
