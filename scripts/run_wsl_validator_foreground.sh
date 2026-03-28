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

exec "${SOLANA_TEST_VALIDATOR_BIN}" \
  --reset \
  --ledger "${LEDGER}" \
  --bind-address 127.0.0.1 \
  --rpc-port "${RPC_PORT}" \
  --faucet-port "${FAUCET_PORT}" \
  --mint "${MINT_PUBKEY}" \
  --bpf-program Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS "${ARTIFACTS}/resource_manager.so" \
  --bpf-program Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnT "${ARTIFACTS}/magic_token.so" \
  --bpf-program Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnU "${ARTIFACTS}/search.so" \
  --bpf-program Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnV "${ARTIFACTS}/item_nft.so" \
  --bpf-program Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnW "${ARTIFACTS}/crafting.so" \
  --bpf-program Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnX "${ARTIFACTS}/marketplace.so"
