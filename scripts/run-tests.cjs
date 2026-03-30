const { spawnSync } = require("node:child_process");
const path = require("node:path");

const repoRoot = path.resolve(__dirname, "..");
const runner = path.resolve(__dirname, "run-tests-wsl.ps1");
const forwardedArgs = process.argv.slice(2);

const command = "powershell.exe";
const args = ["-ExecutionPolicy", "Bypass", "-File", runner, ...forwardedArgs];

const result = spawnSync(command, args, {
  cwd: repoRoot,
  stdio: "inherit",
});

if (result.error) {
  console.error(`Failed to start ${command}: ${result.error.message}`);
  process.exit(1);
}

process.exit(result.status ?? 1);
