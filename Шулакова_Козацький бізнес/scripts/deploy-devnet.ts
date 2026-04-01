import { existsSync } from "fs";
import { homedir } from "os";
import { join } from "path";
import { spawnSync } from "child_process";

type ProgramName =
  | "resource_manager"
  | "item_nft"
  | "magic_token"
  | "search"
  | "crafting"
  | "marketplace";

const PROGRAM_IDS: Record<ProgramName, string> = {
  resource_manager: "G5AyDeysXW9aZohFtEH37M1TavtqgysnStJhkQVCNxtK",
  item_nft: "HwHFzeKMP3pCW2gEo4s1HTZ5camnjiAv7UjnrgrZ6Wfa",
  magic_token: "EApme71CfjrdH4UEsTRwKVvCyoKDqTbByurUvZSvmp7U",
  search: "9n7vWXyeeTH8Qv4zC6mFFhEeGjwbG1LKDV5ni5H6tEEp",
  crafting: "dtxvpAKVWntxiLckJyX2CBuB7B3cFxqwSQsGQkd97kG",
  marketplace: "EYUdhNpcBMk3qkxtpExJyCt3CfBsUN19qxDNRAmCuM7m",
};

function runOrThrow(
  command: string,
  args: string[],
  captureOutput = false,
): string {
  const result = spawnSync(command, args, {
    stdio: captureOutput ? "pipe" : "inherit",
    encoding: "utf8",
  });

  if (result.status !== 0) {
    if (captureOutput && result.stderr) {
      process.stderr.write(result.stderr);
    }
    throw new Error(`Command failed: ${command} ${args.join(" ")}`);
  }

  return captureOutput ? (result.stdout ?? "").trim() : "";
}

function commandExists(command: string): boolean {
  return spawnSync("which", [command], { stdio: "ignore" }).status === 0;
}

function expandHome(inputPath: string): string {
  if (inputPath === "~") {
    return homedir();
  }
  if (inputPath.startsWith("~/")) {
    return join(homedir(), inputPath.slice(2));
  }
  return inputPath;
}

function readWalletPath(): string {
  const fromEnv = process.env.WALLET;
  if (fromEnv && fromEnv.trim()) {
    return expandHome(fromEnv.trim());
  }

  const configText = runOrThrow("solana", ["config", "get"], true);
  const match = configText.match(/Keypair Path:\s*(.+)$/m);
  if (!match) {
    throw new Error("Could not detect wallet path from `solana config get`.");
  }

  return expandHome(match[1].trim());
}

function readLamportBalance(clusterUrl: string, walletPath: string): number {
  const balanceText = runOrThrow(
    "solana",
    ["balance", "--url", clusterUrl, "--lamports", "-k", walletPath],
    true,
  );
  const match = balanceText.match(/^(\d+)/);
  if (!match) {
    throw new Error(`Could not parse lamport balance: ${balanceText}`);
  }

  return Number(match[1]);
}

function validateProgramName(
  value: string | undefined,
): ProgramName | undefined {
  if (!value) {
    return undefined;
  }

  if (value in PROGRAM_IDS) {
    return value as ProgramName;
  }

  const names = Object.keys(PROGRAM_IDS).join(", ");
  throw new Error(`Unknown program name: ${value}. Allowed values: ${names}`);
}

function main() {
  const programName = validateProgramName(process.argv[2]);
  const clusterUrl = process.env.CLUSTER_URL ?? "https://api.devnet.solana.com";
  const minBalanceLamports = Number(
    process.env.MIN_BALANCE_LAMPORTS ?? "3000000000",
  );
  const skipBuild = process.env.SKIP_BUILD === "1";

  if (!Number.isFinite(minBalanceLamports) || minBalanceLamports <= 0) {
    throw new Error("MIN_BALANCE_LAMPORTS must be a positive number.");
  }

  for (const command of ["anchor", "solana"]) {
    if (!commandExists(command)) {
      throw new Error(`Missing required command: ${command}`);
    }
  }

  const walletPath = readWalletPath();
  if (!existsSync(walletPath)) {
    throw new Error(`Wallet file not found: ${walletPath}`);
  }

  const balance = readLamportBalance(clusterUrl, walletPath);
  if (balance < minBalanceLamports) {
    throw new Error(
      `Insufficient balance: ${balance} lamports. Required minimum: ${minBalanceLamports} lamports.`,
    );
  }

  if (!skipBuild) {
    console.log("Running clean build...");
    runOrThrow("anchor", ["clean"]);
    runOrThrow("anchor", ["build"]);
  }

  const deployArgs = [
    "deploy",
    "--provider.cluster",
    "devnet",
    "--provider.wallet",
    walletPath,
  ];
  if (programName) {
    deployArgs.push("--program-name", programName);
  }

  console.log("Deploying to Devnet...");
  runOrThrow("anchor", deployArgs);

  console.log("Verifying deployed programs...");
  if (programName) {
    runOrThrow("solana", [
      "program",
      "show",
      "--url",
      clusterUrl,
      PROGRAM_IDS[programName],
    ]);
  } else {
    for (const programId of Object.values(PROGRAM_IDS)) {
      runOrThrow("solana", ["program", "show", "--url", clusterUrl, programId]);
    }
  }

  console.log("Devnet deploy completed.");
}

try {
  main();
} catch (error) {
  const message = error instanceof Error ? error.message : String(error);
  console.error(message);
  process.exit(1);
}
