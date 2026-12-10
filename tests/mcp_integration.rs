use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use std::{
    error::Error,
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};
use tokio::runtime::{Builder, Runtime};
use url::Url;
use uuid::Uuid;

struct TestRecord {
    id: String,
    title: String,
    agent_id: &'static str,
}

struct TestRecords {
    runtime: Runtime,
    database_url: String,
    records: Vec<TestRecord>,
}

impl TestRecords {
    fn connect(database_url: &str) -> Result<Self, Box<dyn Error>> {
        let expected_database = Url::parse(database_url)?
            .path()
            .trim_start_matches('/')
            .to_owned();
        let runtime = Builder::new_current_thread().enable_all().build()?;
        let pool = runtime.block_on(
            PgPoolOptions::new()
                .max_connections(1)
                .connect(database_url),
        )?;
        let actual_database: String = runtime.block_on(
            sqlx::query_scalar("SELECT current_database()")
                .persistent(false)
                .fetch_one(&pool),
        )?;
        if actual_database != expected_database {
            return Err("test database identity does not match the connection URL".into());
        }
        runtime.block_on(pool.close());
        Ok(Self {
            runtime,
            database_url: database_url.to_owned(),
            records: Vec::new(),
        })
    }

    fn track(
        &mut self,
        response: &Value,
        title: &str,
        agent_id: &'static str,
    ) -> Result<String, Box<dyn Error>> {
        let id = response["result"]["structuredContent"]["id"]
            .as_str()
            .ok_or("missing document id")?;
        Uuid::parse_str(id)?;
        self.records.push(TestRecord {
            id: id.to_owned(),
            title: title.to_owned(),
            agent_id,
        });
        Ok(id.to_owned())
    }

    fn cleanup(&mut self) -> Result<(), Box<dyn Error>> {
        let pool = self.runtime.block_on(
            PgPoolOptions::new()
                .max_connections(1)
                .connect(&self.database_url),
        )?;
        while let Some(record) = self.records.last() {
            let affected = self.runtime.block_on(
                sqlx::query(
                    "DELETE FROM knowledge_documents WHERE id = $1::uuid AND title = $2 AND agent_id = $3",
                )
                .bind(&record.id)
                .bind(&record.title)
                .bind(record.agent_id)
                .persistent(false)
                .execute(&pool),
            )?.rows_affected();
            if affected != 1 {
                return Err("test cleanup could not confirm ownership of a document".into());
            }
            self.records.pop();
        }
        self.runtime.block_on(pool.close());
        Ok(())
    }
}

impl Drop for TestRecords {
    fn drop(&mut self) {
        if !self.records.is_empty() && self.cleanup().is_err() {
            eprintln!("knowx test cleanup failed for test-owned document IDs");
        }
    }
}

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
#[ignore = "requires a disposable PostgreSQL URL and KNOWX_TEST_DISPOSABLE=yes"]
fn postgres_mcp_round_trip_and_restart() -> Result<(), Box<dyn Error>> {
    if std::env::var("KNOWX_TEST_DISPOSABLE").as_deref() != Ok("yes") {
        return Err("set KNOWX_TEST_DISPOSABLE=yes only for a disposable test database".into());
    }
    let url = std::env::var("KNOWX_TEST_DATABASE_URL")?;
    let runtime_url = std::env::var("KNOWX_TEST_RUNTIME_URL").unwrap_or_else(|_| url.clone());
    let mut records = TestRecords::connect(&runtime_url)?;
    TestRecords::connect(&url)?;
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
    let id = records.track(&created, &title, "codex")?;
    assert_eq!(created["result"]["isError"], false);
    let document = &created["result"]["structuredContent"];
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
    assert_eq!(
        page["result"]["structuredContent"]["documents"][0]["title"],
        title
    );
    assert_eq!(
        page["result"]["structuredContent"]["documents"][0]["agent_id"],
        "codex"
    );
    assert_eq!(
        page["result"]["structuredContent"]["documents"][0]["created_at"],
        document["created_at"]
    );
    assert!(
        page["result"]["structuredContent"]["documents"][0]
            .get("content")
            .is_none()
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
    let other_title = format!("Second client {}", Uuid::new_v4());
    let other = second.call(
        "create_document",
        json!({"title":other_title,"content":"# Another"}),
    )?;
    records.track(&other, &other_title, "hermes")?;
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
    drop(restarted);
    records.cleanup()?;
    Ok(())
}
