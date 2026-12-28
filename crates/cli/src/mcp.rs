//! The MCP server. Standard output carries the protocol, so nothing else may
//! print to it while the server runs.

use std::error::Error;

use hello_rust_core::Greeting;
use rmcp::{
    Json, ServerHandler, ServiceExt, handler::server::wrapper::Parameters, tool, tool_handler,
    tool_router, transport::stdio,
};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
struct GreetParams {
    /// Who to greet
    name: String,
}

struct Server;

#[tool_router]
impl Server {
    /// Greet someone by name
    #[tool]
    async fn greet(
        &self,
        Parameters(GreetParams { name }): Parameters<GreetParams>,
    ) -> Result<Json<Greeting>, String> {
        hello_rust_core::greet(&name)
            .map(Json)
            .map_err(|error| error.to_string())
    }
}

#[tool_handler(name = "hello-rust")]
impl ServerHandler for Server {}

/// Serves until the client closes standard input.
pub fn serve() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let result = runtime.block_on(async {
        Server.serve(stdio()).await?.waiting().await?;
        Ok(())
    });
    // A blocked read of standard input can't be cancelled, so don't wait for it.
    runtime.shutdown_background();
    result
}
