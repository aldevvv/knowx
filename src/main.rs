mod config;
mod db;
mod knowledge;
mod mcp;

use rmcp::{ServiceExt, transport::stdio};

#[tokio::main]
async fn main() {
    if let Err(message) = run().await {
        eprintln!("knowx : {message}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), &'static str> {
    let command = std::env::args().nth(1);
    match command.as_deref() {
        Some("migrate") => {
            let options = config::migration_database_options()?;
            db::migrate(options)
                .await
                .map_err(|_| "database migration failed")?;
            eprintln!("knowx : migrations complete");
            Ok(())
        }
        None | Some("serve") => {
            let config = config::RuntimeConfig::from_env()?;
            let pool = db::connect(config.database_options)
                .await
                .map_err(|_| "database connection failed")?;
            let service = mcp::KnowxServer::new(pool, config.agent_id)
                .serve(stdio())
                .await
                .map_err(|_| "MCP initialization failed")?;
            service
                .waiting()
                .await
                .map_err(|_| "MCP service stopped unexpectedly")?;
            Ok(())
        }
        _ => Err("usage : knowx [serve|migrate]"),
    }
}
