#!/usr/bin/env bash
#
# Automated Solana Devnet deployment for "Козацький бізнес"
#
# Usage:
#   chmod +x scripts/deploy-devnet.sh
#   ./scripts/deploy-devnet.sh
#
# What it does:
#   1. Checks prerequisites (solana, anchor, node, yarn)
#   2. Installs Node.js dependencies
#   3. Copies canonical keypairs from programs/ to target/deploy/
#   4. Runs `anchor keys sync` to update declare_id! and Anchor.toml
#   5. Builds all 6 Anchor programs (with synced IDs)
#   6. Reads program IDs dynamically from keypairs
#   7. Configures Solana CLI for devnet
#   8. Checks wallet and SOL balance (attempts airdrop if needed)
#   9. Updates Anchor.toml to cluster = "devnet"
#  10. Deploys all 6 programs to devnet
#  11. Verifies each program is on-chain
#  12. Initializes on-chain state (setup.ts)
#  13. Runs demo.ts for end-to-end verification
#  14. Prints summary with Explorer links

set -euo pipefail

# ---------- colors ----------
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

# ---------- program names ----------
PROGRAM_NAMES=( "resource_manager" "magic_token" "item_nft" "search" "crafting" "marketplace" )
PROGRAM_COUNT=${#PROGRAM_NAMES[@]}

# Program IDs are populated dynamically from keypairs (see step 4)
PROGRAM_IDS=()

DEVNET_URL="https://api.devnet.solana.com"
MIN_SOL=15
AIRDROP_CHUNK=2
ANCHOR_TOML="Anchor.toml"
STEP=0

# ---------- helpers ----------
step() {
  STEP=$((STEP + 1))
  echo ""
  echo -e "${BOLD}${BLUE}═══════════════════════════════════════════════════════════════${NC}"
  echo -e "${BOLD}${BLUE}  Крок ${STEP}: $1${NC}"
  echo -e "${BOLD}${BLUE}═══════════════════════════════════════════════════════════════${NC}"
}

ok()   { echo -e "  ${GREEN}✔${NC} $1"; }
warn() { echo -e "  ${YELLOW}⚠${NC} $1"; }
fail() { echo -e "  ${RED}✘${NC} $1"; exit 1; }
info() { echo -e "  ${CYAN}ℹ${NC} $1"; }

command_exists() { command -v "$1" &>/dev/null; }

# ---------- step 1: prerequisites ----------
step "Перевірка передумов"

if ! command_exists solana; then
  fail "solana CLI не знайдено. Встановіть: sh -c \"\$(curl -sSfL https://release.anza.xyz/stable/install)\""
fi
SOLANA_VER=$(solana --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
ok "solana ${SOLANA_VER}"

if ! command_exists anchor; then
  fail "anchor CLI не знайдено. Встановіть: cargo install --git https://github.com/coral-xyz/anchor avm --force && avm install 0.32.1"
fi
ANCHOR_VER=$(anchor --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
if [ "$ANCHOR_VER" != "0.32.1" ]; then
  warn "anchor ${ANCHOR_VER} (очікується 0.32.1). Запустіть: avm use 0.32.1"
fi
ok "anchor ${ANCHOR_VER}"

if ! command_exists node; then
  fail "node не знайдено. Встановіть Node.js >= 18"
fi
NODE_VER=$(node --version | grep -oE '[0-9]+' | head -1)
if [ "$NODE_VER" -lt 18 ]; then
  fail "node v${NODE_VER} — потрібно >= 18"
fi
ok "node $(node --version)"

if ! command_exists yarn; then
  fail "yarn не знайдено. Встановіть: npm install -g yarn"
fi
ok "yarn $(yarn --version)"

if ! command_exists rustc; then
  fail "rustc не знайдено. Встановіть Rust: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
fi
ok "rustc $(rustc --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+')"

# ---------- step 2: yarn install ----------
step "Встановлення Node.js залежностей"

if [ ! -d "node_modules" ]; then
  info "Запускаємо yarn install..."
  yarn install --frozen-lockfile 2>&1 | tail -3
  ok "Залежності встановлені"
else
  ok "node_modules вже існує"
fi

# ---------- step 3: sync keypairs ----------
step "Синхронізація keypair-файлів програм"

mkdir -p target/deploy

KEYPAIR_SYNCED=0
for name in "${PROGRAM_NAMES[@]}"; do
  SRC="programs/${name}/${name}-keypair.json"
  DST="target/deploy/${name}-keypair.json"
  if [ -f "$SRC" ]; then
    cp "$SRC" "$DST"
    PUBKEY=$(solana-keygen pubkey "$DST")
    ok "${name}: ${PUBKEY}"
    KEYPAIR_SYNCED=$((KEYPAIR_SYNCED + 1))
  else
    fail "Keypair не знайдено: ${SRC}"
  fi
done

if [ "$KEYPAIR_SYNCED" -ne "$PROGRAM_COUNT" ]; then
  fail "Очікувалось ${PROGRAM_COUNT} keypair-файлів, знайдено ${KEYPAIR_SYNCED}"
fi
ok "Всі ${KEYPAIR_SYNCED} keypair-файлів скопійовано до target/deploy/"

# ---------- step 4: anchor keys sync ----------
step "Синхронізація Program IDs (anchor keys sync)"

info "Оновлюємо declare_id!() та Anchor.toml з keypair-файлів..."
anchor keys sync 2>&1
ok "declare_id!() синхронізовано з keypair-файлами"

# anchor keys sync only updates the active cluster section;
# explicitly update ALL occurrences in Anchor.toml so both localnet and devnet stay in sync
for idx in $(seq 0 $((PROGRAM_COUNT - 1))); do
  name="${PROGRAM_NAMES[$idx]}"
  PID=$(solana-keygen pubkey "target/deploy/${name}-keypair.json")
  PROGRAM_IDS+=("$PID")
  if [[ "$(uname)" == "Darwin" ]]; then
    sed -i '' "s|^${name} = \"[^\"]*\"|${name} = \"${PID}\"|g" "$ANCHOR_TOML"
  else
    sed -i "s|^${name} = \"[^\"]*\"|${name} = \"${PID}\"|g" "$ANCHOR_TOML"
  fi
  ok "${name} = ${PID}"
done
ok "Anchor.toml оновлено (localnet + devnet)"

# ---------- step 5: anchor build ----------
step "Збірка програм (anchor build)"

anchor build 2>&1 | tail -5
ok "Збірка завершена"

SO_FOUND=0
for idx in $(seq 0 $((PROGRAM_COUNT - 1))); do
  name="${PROGRAM_NAMES[$idx]}"
  if [ -f "target/deploy/${name}.so" ]; then
    ok "${name}.so ($(du -h "target/deploy/${name}.so" | cut -f1))"
    SO_FOUND=$((SO_FOUND + 1))
  else
    fail "${name}.so не знайдено"
  fi
done

if [ "$SO_FOUND" -ne "$PROGRAM_COUNT" ]; then
  fail "Очікувалось ${PROGRAM_COUNT} .so файлів, знайдено ${SO_FOUND}"
fi

# ---------- step 6: configure devnet ----------
step "Налаштування Solana CLI на Devnet"

solana config set --url devnet >/dev/null 2>&1
CURRENT_URL=$(solana config get | grep "RPC URL" | awk '{print $3}')
ok "RPC URL: ${CURRENT_URL}"

# ---------- step 7: wallet check ----------
step "Перевірка гаманця"

WALLET_PATH="$HOME/.config/solana/id.json"
if [ ! -f "$WALLET_PATH" ]; then
  info "Гаманець не знайдено, створюємо новий..."
  solana-keygen new --outfile "$WALLET_PATH" --no-bip39-passphrase --force
  ok "Новий гаманець створено"
fi

WALLET_ADDR=$(solana address)
ok "Адреса: ${WALLET_ADDR}"

# ---------- step 8: SOL balance & airdrop ----------
step "Перевірка балансу SOL"

get_balance() {
  solana balance --url devnet 2>/dev/null | grep -oE '[0-9]+\.?[0-9]*' | head -1
}

BALANCE=$(get_balance)
ok "Поточний баланс: ${BALANCE} SOL"

BALANCE_INT=${BALANCE%%.*}
if [ "$BALANCE_INT" -lt "$MIN_SOL" ]; then
  NEED=$((MIN_SOL - BALANCE_INT))
  warn "Потрібно ще ~${NEED} SOL для деплою"
  info "Намагаємось зробити airdrop (максимум 3 спроби)..."

  MAX_AIRDROP_ATTEMPTS=3
  CONSECUTIVE_FAILS=0
  for i in $(seq 1 "$MAX_AIRDROP_ATTEMPTS"); do
    CURRENT_BAL=$(get_balance)
    CURRENT_INT=${CURRENT_BAL%%.*}
    if [ "$CURRENT_INT" -ge "$MIN_SOL" ]; then
      break
    fi

    if solana airdrop "$AIRDROP_CHUNK" --url devnet >/dev/null 2>&1; then
      ok "Airdrop ${AIRDROP_CHUNK} SOL (спроба ${i})"
      CONSECUTIVE_FAILS=0
      sleep 15
    else
      CONSECUTIVE_FAILS=$((CONSECUTIVE_FAILS + 1))
      warn "Airdrop не вдався (спроба ${i}/${MAX_AIRDROP_ATTEMPTS})"
      if [ "$CONSECUTIVE_FAILS" -ge 2 ]; then
        warn "Фаусет недоступний — переходимо до ручного поповнення"
        break
      fi
      sleep 5
    fi
  done

  BALANCE=$(get_balance)
  BALANCE_INT=${BALANCE%%.*}
  ok "Баланс після airdrop: ${BALANCE} SOL"

  if [ "$BALANCE_INT" -lt "$MIN_SOL" ]; then
    echo ""
    warn "Баланс ${BALANCE} SOL менше рекомендованих ${MIN_SOL} SOL"
    echo ""
    echo -e "  ${BOLD}Поповніть гаманець вручну:${NC}"
    echo -e "  ${CYAN}1.${NC} Відкрийте ${BOLD}https://faucet.solana.com${NC}"
    echo -e "  ${CYAN}2.${NC} Вставте адресу: ${BOLD}${WALLET_ADDR}${NC}"
    echo -e "  ${CYAN}3.${NC} Запросіть SOL (потрібно ~${NEED} SOL, по 2-5 за раз)"
    echo -e "  ${CYAN}4.${NC} Після поповнення натисніть ${BOLD}y${NC} щоб продовжити"
    echo ""
    read -r -p "  Продовжити деплой? (y/N): " CONTINUE
    if [[ ! "$CONTINUE" =~ ^[Yy]$ ]]; then
      info "Деплой скасовано. Поповніть баланс і запустіть скрипт знову."
      exit 0
    fi
    BALANCE=$(get_balance)
    ok "Баланс після поповнення: ${BALANCE} SOL"
  fi
else
  ok "Баланс достатній: ${BALANCE} SOL (потрібно ~${MIN_SOL})"
fi

# ---------- step 9: update Anchor.toml ----------
step "Оновлення Anchor.toml (cluster = devnet)"

ORIGINAL_CLUSTER=$(grep -E '^\s*cluster\s*=' "$ANCHOR_TOML" | head -1 | tr -d ' "' | cut -d= -f2)
info "Поточний cluster: ${ORIGINAL_CLUSTER}"

if [ "$ORIGINAL_CLUSTER" != "devnet" ] && [ "$ORIGINAL_CLUSTER" != "Devnet" ]; then
  cp "$ANCHOR_TOML" "${ANCHOR_TOML}.bak"
  if [[ "$(uname)" == "Darwin" ]]; then
    sed -i '' 's/cluster = "[^"]*"/cluster = "devnet"/' "$ANCHOR_TOML"
  else
    sed -i 's/cluster = "[^"]*"/cluster = "devnet"/' "$ANCHOR_TOML"
  fi
  ok "Anchor.toml оновлено: cluster = \"devnet\""
  ok "Бекап збережено: ${ANCHOR_TOML}.bak"
else
  ok "Anchor.toml вже налаштовано на devnet"
fi

# Trap to restore Anchor.toml on failure
restore_anchor_toml() {
  if [ -f "${ANCHOR_TOML}.bak" ]; then
    cp "${ANCHOR_TOML}.bak" "$ANCHOR_TOML"
    info "Anchor.toml відновлено з бекапу"
  fi
}
trap restore_anchor_toml ERR

# ---------- step 10: deploy ----------
step "Деплой програм на Devnet"

info "Це може зайняти 3-5 хвилин..."
echo ""

DEPLOY_FAILED=0
for idx in $(seq 0 $((PROGRAM_COUNT - 1))); do
  name="${PROGRAM_NAMES[$idx]}"
  echo -e "  ${CYAN}▸${NC} Деплоїмо ${BOLD}${name}${NC}..."
  if anchor deploy --provider.cluster devnet --program-name "$name" 2>&1 | tail -2; then
    ok "${name} задеплоєно"
  else
    warn "${name} — помилка деплою (можливо, вже задеплоєна або недостатньо SOL)"
    DEPLOY_FAILED=$((DEPLOY_FAILED + 1))
  fi
  echo ""
done

BALANCE_AFTER=$(get_balance)
info "Баланс SOL після деплою: ${BALANCE_AFTER}"

# ---------- step 11: verify deployment ----------
step "Верифікація деплою"

VERIFIED=0

for idx in $(seq 0 $((PROGRAM_COUNT - 1))); do
  name="${PROGRAM_NAMES[$idx]}"
  PID="${PROGRAM_IDS[$idx]}"
  if solana program show "$PID" --url devnet >/dev/null 2>&1; then
    ok "${name}: ${PID}"
    VERIFIED=$((VERIFIED + 1))
  else
    warn "${name}: ${PID} — НЕ знайдено на devnet"
  fi
done

echo ""
if [ "$VERIFIED" -eq "$PROGRAM_COUNT" ]; then
  ok "Всі ${PROGRAM_COUNT}/${PROGRAM_COUNT} програм верифіковано на devnet"
else
  warn "Верифіковано ${VERIFIED}/${PROGRAM_COUNT} програм"
  if [ "$VERIFIED" -eq 0 ]; then
    fail "Жодна програма не задеплоєна. Перевірте баланс SOL та спробуйте знову."
  fi
fi

# ---------- step 12: initialize on-chain state ----------
step "Ініціалізація он-чейн стану (setup.ts)"

info "Створюємо PDA, мінти ресурсів, MagicToken, GameConfig..."
echo ""

export ANCHOR_PROVIDER_URL="$DEVNET_URL"
export ANCHOR_WALLET="$WALLET_PATH"

if npx ts-node scripts/setup.ts 2>&1; then
  ok "Он-чейн стан ініціалізовано"
else
  warn "setup.ts завершився з помилкою (PDA можуть вже існувати — це нормально)"
fi

# ---------- step 13: run demo ----------
step "Запуск демо для фінальної верифікації (demo.ts)"

info "Повний ігровий цикл: реєстрація → пошук → крафт → продаж..."
echo ""

if npx ts-node scripts/demo.ts 2>&1; then
  ok "Демо пройшло успішно — все працює на devnet!"
else
  warn "demo.ts завершився з помилкою (можливо, cooldown або вже ініціалізований гравець)"
  info "Спробуйте запустити вручну: npx ts-node scripts/demo.ts"
fi

# ---------- step 14: summary ----------
echo ""
echo -e "${BOLD}${GREEN}═══════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}${GREEN}  ДЕПЛОЙ ЗАВЕРШЕНО!${NC}"
echo -e "${BOLD}${GREEN}═══════════════════════════════════════════════════════════════${NC}"
echo ""
echo -e "${BOLD}Гаманець:${NC} ${WALLET_ADDR}"
echo -e "${BOLD}Баланс:${NC}  $(get_balance) SOL"
echo -e "${BOLD}Мережа:${NC}  Solana Devnet"
echo ""
echo -e "${BOLD}Програми (Program IDs):${NC}"
for idx in $(seq 0 $((PROGRAM_COUNT - 1))); do
  printf "  %-20s %s\n" "${PROGRAM_NAMES[$idx]}" "${PROGRAM_IDS[$idx]}"
done
echo ""
echo -e "${BOLD}Посилання на Solana Explorer (Devnet):${NC}"
for idx in $(seq 0 $((PROGRAM_COUNT - 1))); do
  echo -e "  ${CYAN}${PROGRAM_NAMES[$idx]}:${NC}"
  echo "    https://explorer.solana.com/address/${PROGRAM_IDS[$idx]}?cluster=devnet"
done
echo ""
