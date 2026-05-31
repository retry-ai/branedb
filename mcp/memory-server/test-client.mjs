// Smoke test: drive the memory MCP server via an MCP SDK client over stdio.
// Requires branedb-server running at BRANEDB_URL (default http://localhost:8108).
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";

const transport = new StdioClientTransport({ command: "node", args: ["server.mjs"] });
const client = new Client({ name: "smoke-test", version: "0.0.0" });
await client.connect(transport);

const tools = await client.listTools();
console.log("TOOLS:", tools.tools.map((t) => t.name).join(", "));

const call = async (name, args) => {
  const r = await client.callTool({ name, arguments: args });
  console.log(`\n> ${name}(${JSON.stringify(args)})\n  ${r.content.map((c) => c.text).join("\n  ")}`);
};

await call("remember", { content: "User prefers Rust for performance-critical code", tags: ["preference", "lang"] });
await call("remember", { content: "The flaky test was an HNSW exact-count assertion", tags: ["decision", "tests"] });
await call("recall", { query: "language preference" });
await call("recall", { query: "flaky test" });
await call("checkpoint", { label: "smoke-test-session" });

await client.close();
console.log("\nOK: smoke test complete");
process.exit(0);
