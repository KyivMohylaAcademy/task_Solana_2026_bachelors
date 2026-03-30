#!/usr/bin/env bash
set -euo pipefail

ARTIFACTS="${1:?artifacts dir is required}"
LEDGER="${2:?ledger dir is required}"
MINT_PUBKEY="${3:?mint pubkey is required}"
RPC_PORT="${4:-8897}"
FAUCET_PORT="${5:-9900}"

mkdir -p "${LEDGER}"

SOLANA_TEST_VALIDATOR_BIN="${SOLANA_TEST_VALIDATOR_BIN:-$(command -v solana-test-validator || true)}"

if [[ -z "${SOLANA_TEST_VALIDATOR_BIN}" ]]; then
  FALLBACK_BIN="${HOME}/.local/share/solana/install/active_release/bin/solana-test-validator"
  if [[ -x "${FALLBACK_BIN}" ]]; then
    SOLANA_TEST_VALIDATOR_BIN="${FALLBACK_BIN}"
  else
    echo "solana-test-validator was not found in WSL PATH." >&2
    echo "Install Solana CLI in WSL or export SOLANA_TEST_VALIDATOR_BIN." >&2
    exit 1
  fi
fi

SOLANA_KEYGEN_BIN="${SOLANA_KEYGEN_BIN:-$(command -v solana-keygen || true)}"

if [[ -z "${SOLANA_KEYGEN_BIN}" ]]; then
  FALLBACK_KEYGEN_BIN="${HOME}/.local/share/solana/install/active_release/bin/solana-keygen"
  if [[ -x "${FALLBACK_KEYGEN_BIN}" ]]; then
    SOLANA_KEYGEN_BIN="${FALLBACK_KEYGEN_BIN}"
  else
    echo "solana-keygen was not found in WSL PATH." >&2
    echo "Install Solana CLI in WSL or export SOLANA_KEYGEN_BIN." >&2
    exit 1
  fi
fi

program_pubkey() {
  local program_name="${1:?program name is required}"
  local keypair_path="${ARTIFACTS}/${program_name}-keypair.json"

  if [[ ! -f "${keypair_path}" ]]; then
    echo "Program keypair was not found: ${keypair_path}" >&2
    exit 1
  fi

  "${SOLANA_KEYGEN_BIN}" pubkey "${keypair_path}"
}

RESOURCE_MANAGER_ID="$(program_pubkey resource_manager)"
MAGIC_TOKEN_ID="$(program_pubkey magic_token)"
SEARCH_ID="$(program_pubkey search)"
ITEM_NFT_ID="$(program_pubkey item_nft)"
CRAFTING_ID="$(program_pubkey crafting)"
MARKETPLACE_ID="$(program_pubkey marketplace)"

exec "${SOLANA_TEST_VALIDATOR_BIN}" \
  --reset \
  --ledger "${LEDGER}" \
  --bind-address 127.0.0.1 \
  --rpc-port "${RPC_PORT}" \
  --faucet-port "${FAUCET_PORT}" \
  --mint "${MINT_PUBKEY}" \
  --bpf-program "${RESOURCE_MANAGER_ID}" "${ARTIFACTS}/resource_manager.so" \
  --bpf-program "${MAGIC_TOKEN_ID}" "${ARTIFACTS}/magic_token.so" \
  --bpf-program "${SEARCH_ID}" "${ARTIFACTS}/search.so" \
  --bpf-program "${ITEM_NFT_ID}" "${ARTIFACTS}/item_nft.so" \
  --bpf-program "${CRAFTING_ID}" "${ARTIFACTS}/crafting.so" \
  --bpf-program "${MARKETPLACE_ID}" "${ARTIFACTS}/marketplace.so"
