// Smoke test: drive the retrieval MCP server via an MCP SDK client over stdio.
// Requires branedb-server running at BRANEDB_URL (default http://localhost:8108)
// with a collection (default "code") indexed and temporal enabled.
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

await call("find", { query: "parse" });
await call("snapshots", {});
await call("expand", { seeds: ["fn:load_config"], depth: 2 });
await call("blast_radius", { seeds: ["fn:parse"], depth: 2 });
await call("ghosts", {});
await call("detect_changes", {}); // delta of the two most recent snapshots

await client.close();
console.log("\nOK: smoke test complete");
process.exit(0);
