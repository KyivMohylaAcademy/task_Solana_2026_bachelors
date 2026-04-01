#!/usr/bin/env bash
#
# Локальна верифікація проекту "Козацький бізнес"
#
# Запуск:
#   chmod +x scripts/run-local.sh
#   ./scripts/run-local.sh              # збірка + всі 27 тестів
#   ./scripts/run-local.sh --build-only # лише збірка (без тестів)
#   ./scripts/run-local.sh --demo       # збірка + тести + демо на локальному валідаторі
#

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$PROJECT_DIR"

# ---------- flags ----------
RUN_TESTS=true
RUN_DEMO=false

for arg in "$@"; do
  case "$arg" in
    --build-only) RUN_TESTS=false ;;
    --demo)       RUN_DEMO=true   ;;
    --help|-h)
      echo "Використання: ./scripts/run-local.sh [--build-only] [--demo]"
      echo ""
      echo "  (без прапорців)  — збірка + всі 27 тестів"
      echo "  --build-only     — лише перевірка передумов та збірка"
      echo "  --demo           — збірка + тести + setup.ts + demo.ts на локальному валідаторі"
      exit 0
      ;;
    *)
      echo "Невідомий прапорець: $arg (спробуйте --help)"
      exit 1
      ;;
  esac
done

# ---------- colors ----------
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

# ---------- program metadata ----------
PROGRAM_NAMES=("resource_manager" "magic_token" "item_nft" "search" "crafting" "marketplace")
PROGRAM_COUNT=${#PROGRAM_NAMES[@]}
# Program IDs are populated dynamically from keypairs (see keypair sync step)
PROGRAM_IDS=()

ANCHOR_TOML="Anchor.toml"
STEP=0
START_TIME=$(date +%s)
VALIDATOR_PID=""

# ---------- phase results ----------
PHASE_PREREQS="skip"
PHASE_DEPS="skip"
PHASE_BUILD="skip"
PHASE_TESTS="skip"
PHASE_DEMO="skip"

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

cleanup() {
  if [ -n "$VALIDATOR_PID" ] && kill -0 "$VALIDATOR_PID" 2>/dev/null; then
    info "Зупиняємо solana-test-validator (PID: $VALIDATOR_PID)..."
    kill "$VALIDATOR_PID" 2>/dev/null || true
    wait "$VALIDATOR_PID" 2>/dev/null || true
    ok "Валідатор зупинено"
  fi
  if [ -f "${ANCHOR_TOML}.local-bak" ]; then
    cp "${ANCHOR_TOML}.local-bak" "$ANCHOR_TOML"
    rm -f "${ANCHOR_TOML}.local-bak"
    info "Anchor.toml відновлено з бекапу"
  fi
}
trap cleanup EXIT

# ╔═══════════════════════════════════════════════════════════════╗
# ║  КРОК 1: ПЕРЕВІРКА ПЕРЕДУМОВ                                 ║
# ╚═══════════════════════════════════════════════════════════════╝
step "Перевірка передумов"

PREREQ_OK=true

if ! command_exists solana; then
  warn "solana CLI не знайдено. Встановіть: sh -c \"\$(curl -sSfL https://release.anza.xyz/stable/install)\""
  PREREQ_OK=false
else
  SOLANA_VER=$(solana --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
  ok "solana ${SOLANA_VER}"
fi

if ! command_exists anchor; then
  warn "anchor CLI не знайдено. Встановіть: cargo install --git https://github.com/coral-xyz/anchor avm --force && avm install 0.32.1"
  PREREQ_OK=false
else
  ANCHOR_VER=$(anchor --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
  if [ "$ANCHOR_VER" != "0.32.1" ]; then
    warn "anchor ${ANCHOR_VER} (очікується 0.32.1). Запустіть: avm use 0.32.1"
  fi
  ok "anchor ${ANCHOR_VER}"
fi

if ! command_exists node; then
  warn "node не знайдено. Встановіть Node.js >= 18"
  PREREQ_OK=false
else
  NODE_VER=$(node --version | grep -oE '[0-9]+' | head -1)
  if [ "$NODE_VER" -lt 18 ]; then
    warn "node v${NODE_VER} — потрібно >= 18"
    PREREQ_OK=false
  else
    ok "node $(node --version)"
  fi
fi

if ! command_exists yarn; then
  warn "yarn не знайдено. Встановіть: npm install -g yarn"
  PREREQ_OK=false
else
  ok "yarn $(yarn --version)"
fi

if ! command_exists rustc; then
  warn "rustc не знайдено. Встановіть Rust: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  PREREQ_OK=false
else
  ok "rustc $(rustc --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+')"
fi

if [ "$PREREQ_OK" = false ]; then
  fail "Не всі передумови виконані. Встановіть відсутні інструменти і спробуйте знову."
fi
PHASE_PREREQS="pass"

# ╔═══════════════════════════════════════════════════════════════╗
# ║  КРОК 2: ВСТАНОВЛЕННЯ ЗАЛЕЖНОСТЕЙ                            ║
# ╚═══════════════════════════════════════════════════════════════╝
step "Встановлення залежностей"

if [ ! -d "node_modules" ]; then
  info "Запускаємо yarn install..."
  yarn install --frozen-lockfile 2>&1 | tail -3
  ok "Node.js залежності встановлені"
else
  ok "node_modules вже існує"
fi

if [ ! -f "tests/fixtures/mpl_token_metadata.so" ]; then
  fail "tests/fixtures/mpl_token_metadata.so не знайдено — цей файл потрібен для genesis у Anchor.toml"
fi
ok "tests/fixtures/mpl_token_metadata.so присутній"

PHASE_DEPS="pass"

# ╔═══════════════════════════════════════════════════════════════╗
# ║  КРОК 3: СИНХРОНІЗАЦІЯ KEYPAIR + PROGRAM IDs                 ║
# ╚═══════════════════════════════════════════════════════════════╝
step "Синхронізація keypair-файлів та Program IDs"

mkdir -p target/deploy

KEYPAIR_SYNCED=0
for name in "${PROGRAM_NAMES[@]}"; do
  SRC="programs/${name}/${name}-keypair.json"
  DST="target/deploy/${name}-keypair.json"
  if [ -f "$SRC" ]; then
    cp "$SRC" "$DST"
    KEYPAIR_SYNCED=$((KEYPAIR_SYNCED + 1))
  else
    fail "Keypair не знайдено: ${SRC}"
  fi
done
ok "Скопійовано ${KEYPAIR_SYNCED} keypair-файлів до target/deploy/"

info "Запускаємо anchor keys sync..."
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

# ╔═══════════════════════════════════════════════════════════════╗
# ║  КРОК 4: ЗБІРКА ПРОГРАМ                                     ║
# ╚═══════════════════════════════════════════════════════════════╝
step "Збірка програм (anchor build)"

anchor build 2>&1 | tail -5
ok "Збірка завершена"

SO_COUNT=0
for name in "${PROGRAM_NAMES[@]}"; do
  [ -f "target/deploy/${name}.so" ] && SO_COUNT=$((SO_COUNT + 1))
done
if [ "$SO_COUNT" -ne "$PROGRAM_COUNT" ]; then
  fail "Очікувалось ${PROGRAM_COUNT} .so файлів, знайдено ${SO_COUNT}"
fi

echo ""
info "Артефакти збірки:"
for name in "${PROGRAM_NAMES[@]}"; do
  SO_FILE="target/deploy/${name}.so"
  if [ -f "$SO_FILE" ]; then
    SIZE=$(du -h "$SO_FILE" | cut -f1)
    ok "${name}.so (${SIZE})"
  else
    fail "${name}.so не знайдено"
  fi
done

PHASE_BUILD="pass"

if [ "$RUN_TESTS" = false ] && [ "$RUN_DEMO" = false ]; then
  # --build-only: skip to summary
  PHASE_TESTS="skip"
  PHASE_DEMO="skip"
else

# ╔═══════════════════════════════════════════════════════════════╗
# ║  КРОК 5: ЗАПУСК ТЕСТІВ                                      ║
# ╚═══════════════════════════════════════════════════════════════╝
if [ "$RUN_TESTS" = true ]; then
  step "Запуск тестів (anchor test)"

  ORIGINAL_CLUSTER=$(grep -E '^\s*cluster\s*=' "$ANCHOR_TOML" | head -1 | tr -d ' "' | cut -d= -f2)
  if [ "$ORIGINAL_CLUSTER" != "Localnet" ] && [ "$ORIGINAL_CLUSTER" != "localnet" ]; then
    cp "$ANCHOR_TOML" "${ANCHOR_TOML}.local-bak"
    if [[ "$(uname)" == "Darwin" ]]; then
      sed -i '' 's/cluster = "[^"]*"/cluster = "Localnet"/' "$ANCHOR_TOML"
    else
      sed -i 's/cluster = "[^"]*"/cluster = "Localnet"/' "$ANCHOR_TOML"
    fi
    warn "Anchor.toml змінено: cluster = \"Localnet\" (було \"${ORIGINAL_CLUSTER}\")"
    info "Оригінал збережено: ${ANCHOR_TOML}.local-bak"
  else
    ok "Anchor.toml вже налаштовано на Localnet"
  fi

  info "Запускаємо anchor test (solana-test-validator + 27 тестів)..."
  info "Це може зайняти 1-3 хвилини..."
  echo ""

  TEST_OUTPUT=$(mktemp)
  set +e
  anchor test 2>&1 | tee "$TEST_OUTPUT"
  TEST_EXIT=$?
  set -e

  echo ""

  PASSING=$(grep -oE '[0-9]+ passing' "$TEST_OUTPUT" | head -1 || echo "")
  FAILING=$(grep -oE '[0-9]+ failing' "$TEST_OUTPUT" | head -1 || echo "")
  rm -f "$TEST_OUTPUT"

  if [ $TEST_EXIT -eq 0 ]; then
    ok "Всі тести пройшли! ${PASSING}"
    PHASE_TESTS="pass"
  else
    warn "Тести завершились з помилками (exit code: ${TEST_EXIT})"
    if [ -n "$PASSING" ]; then info "Passed: ${PASSING}"; fi
    if [ -n "$FAILING" ]; then warn "Failed: ${FAILING}"; fi
    PHASE_TESTS="fail"
  fi

  if [ -f "${ANCHOR_TOML}.local-bak" ]; then
    cp "${ANCHOR_TOML}.local-bak" "$ANCHOR_TOML"
    rm -f "${ANCHOR_TOML}.local-bak"
    ok "Anchor.toml відновлено"
  fi
fi

# ╔═══════════════════════════════════════════════════════════════╗
# ║  КРОК 6: ДЕМО НА ЛОКАЛЬНОМУ ВАЛІДАТОРІ (--demo)             ║
# ╚═══════════════════════════════════════════════════════════════╝
if [ "$RUN_DEMO" = true ]; then
  step "Демо на локальному валідаторі"

  ORIGINAL_CLUSTER=$(grep -E '^\s*cluster\s*=' "$ANCHOR_TOML" | head -1 | tr -d ' "' | cut -d= -f2)
  if [ "$ORIGINAL_CLUSTER" != "Localnet" ] && [ "$ORIGINAL_CLUSTER" != "localnet" ]; then
    cp "$ANCHOR_TOML" "${ANCHOR_TOML}.local-bak"
    if [[ "$(uname)" == "Darwin" ]]; then
      sed -i '' 's/cluster = "[^"]*"/cluster = "Localnet"/' "$ANCHOR_TOML"
    else
      sed -i 's/cluster = "[^"]*"/cluster = "Localnet"/' "$ANCHOR_TOML"
    fi
    warn "Anchor.toml змінено: cluster = \"Localnet\" (було \"${ORIGINAL_CLUSTER}\")"
  fi

  info "Запускаємо solana-test-validator з усіма програмами..."

  LEDGER_DIR=$(mktemp -d)

  BPF_FLAGS=""
  for i in $(seq 0 $((PROGRAM_COUNT - 1))); do
    BPF_FLAGS="$BPF_FLAGS --bpf-program ${PROGRAM_IDS[$i]} target/deploy/${PROGRAM_NAMES[$i]}.so"
  done

  # shellcheck disable=SC2086
  solana-test-validator \
    --ledger "$LEDGER_DIR" \
    $BPF_FLAGS \
    --bpf-program metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s tests/fixtures/mpl_token_metadata.so \
    --reset \
    --quiet &
  VALIDATOR_PID=$!

  sleep 5
  if ! kill -0 "$VALIDATOR_PID" 2>/dev/null; then
    fail "solana-test-validator не вдалося запустити"
  fi
  ok "Валідатор запущено (PID: $VALIDATOR_PID)"

  for i in $(seq 0 $((PROGRAM_COUNT - 1))); do
    ok "${PROGRAM_NAMES[$i]} завантажено за адресою ${PROGRAM_IDS[$i]}"
  done
  ok "mpl_token_metadata завантажено (Metaplex)"

  solana config set --url localhost >/dev/null 2>&1
  ok "Solana CLI налаштовано на localhost"

  WALLET_PATH="$HOME/.config/solana/id.json"
  if [ ! -f "$WALLET_PATH" ]; then
    solana-keygen new --outfile "$WALLET_PATH" --no-bip39-passphrase --force >/dev/null 2>&1
    ok "Створено новий гаманець"
  fi

  info "Аірдроп SOL на адміна..."
  solana airdrop 100 --url localhost >/dev/null 2>&1
  ok "Адмін отримав 100 SOL"

  export ANCHOR_PROVIDER_URL="http://localhost:8899"
  export ANCHOR_WALLET="$WALLET_PATH"

  echo ""
  info "Запускаємо setup.ts (ініціалізація он-чейн стану)..."
  echo ""
  SETUP_OUTPUT=$(mktemp)
  set +e
  npx ts-node scripts/setup.ts 2>&1 | tee "$SETUP_OUTPUT"
  SETUP_EXIT=$?
  set -e

  if [ $SETUP_EXIT -eq 0 ] && ! grep -qi "error\|failed\|Error" "$SETUP_OUTPUT"; then
    ok "setup.ts — успішно"
  else
    warn "setup.ts завершився з помилками (перевірте вивід вище)"
  fi
  rm -f "$SETUP_OUTPUT"

  echo ""
  info "Запускаємо demo.ts (повний ігровий цикл)..."
  echo ""
  DEMO_OUTPUT=$(mktemp)
  set +e
  npx ts-node scripts/demo.ts 2>&1 | tee "$DEMO_OUTPUT"
  DEMO_EXIT=$?
  set -e

  if [ $DEMO_EXIT -eq 0 ] && ! grep -qi "error\|failed\|Error" "$DEMO_OUTPUT"; then
    ok "demo.ts — успішно"
    PHASE_DEMO="pass"
  else
    warn "demo.ts завершився з помилками (перевірте вивід вище)"
    PHASE_DEMO="fail"
  fi
  rm -f "$DEMO_OUTPUT"

  info "Зупиняємо валідатор..."
  kill "$VALIDATOR_PID" 2>/dev/null || true
  wait "$VALIDATOR_PID" 2>/dev/null || true
  VALIDATOR_PID=""
  rm -rf "$LEDGER_DIR"
  ok "Валідатор зупинено, тимчасовий ledger видалено"

  if [ -f "${ANCHOR_TOML}.local-bak" ]; then
    cp "${ANCHOR_TOML}.local-bak" "$ANCHOR_TOML"
    rm -f "${ANCHOR_TOML}.local-bak"
    ok "Anchor.toml відновлено"
  fi
fi

fi # end of tests/demo block

# ╔═══════════════════════════════════════════════════════════════╗
# ║  ПІДСУМОК                                                    ║
# ╚═══════════════════════════════════════════════════════════════╝
END_TIME=$(date +%s)
ELAPSED=$((END_TIME - START_TIME))
MINUTES=$((ELAPSED / 60))
SECONDS=$((ELAPSED % 60))

echo ""
echo -e "${BOLD}${BLUE}═══════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}${BLUE}  ПІДСУМОК ВЕРИФІКАЦІЇ${NC}"
echo -e "${BOLD}${BLUE}═══════════════════════════════════════════════════════════════${NC}"
echo ""

print_phase() {
  local label="$1"
  local result="$2"
  case "$result" in
    pass) echo -e "  ${GREEN}✔${NC} ${label}" ;;
    fail) echo -e "  ${RED}✘${NC} ${label}" ;;
    skip) echo -e "  ${CYAN}—${NC} ${label} (пропущено)" ;;
  esac
}

print_phase "Передумови"          "$PHASE_PREREQS"
print_phase "Залежності"          "$PHASE_DEPS"
print_phase "Збірка (6 програм)"  "$PHASE_BUILD"
print_phase "Тести (27 тестів)"   "$PHASE_TESTS"
print_phase "Демо (setup + demo)" "$PHASE_DEMO"

echo ""
echo -e "${BOLD}Програми (Program IDs):${NC}"
for i in $(seq 0 $((PROGRAM_COUNT - 1))); do
  printf "  %-20s %s\n" "${PROGRAM_NAMES[$i]}" "${PROGRAM_IDS[$i]}"
done

echo ""
echo -e "${BOLD}Час виконання:${NC} ${MINUTES}хв ${SECONDS}с"
echo ""

ALL_OK=true
for phase in "$PHASE_PREREQS" "$PHASE_DEPS" "$PHASE_BUILD" "$PHASE_TESTS" "$PHASE_DEMO"; do
  if [ "$phase" = "fail" ]; then
    ALL_OK=false
    break
  fi
done

if [ "$ALL_OK" = true ]; then
  echo -e "${BOLD}${GREEN}  Все працює!${NC}"
else
  echo -e "${BOLD}${YELLOW}  Деякі кроки завершились з помилками. Перевірте вивід вище.${NC}"
fi
echo ""
