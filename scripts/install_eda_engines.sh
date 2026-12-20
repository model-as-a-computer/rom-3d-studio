#!/usr/bin/env bash
# ==============================================================================
# ROM-3D Studio V4.5 — Zero-Sudo Native Multi-Physics EDA Engine Installer
# Supports: macOS (Apple Silicon arm64 / Intel x86_64) & Linux (x86_64 / aarch64)
#
# Installs cleanly into user-space (~/.local/eda & ~/.local/bin) with ZERO sudo:
#   1. CalculiX (ccx)        — 3D C3D8 Solid Thermomechanical Thermal+Warpage FEA
#   2. Verilator             — Synthesizable GF(2^10) BCH-512 Hardware RTL -> .vcd
#   3. ngspice-47            — 200-Node Bitline RC + 13T BSIM4 StrongARM 100-MC
#   4. OpenAI Codex CLI      — Detects local `codex` (optional; Offline EDA works too)
#
# Usage:
#   ./scripts/install_eda_engines.sh           # Install missing engines (idempotent)
#   ./scripts/install_eda_engines.sh --check   # Check current installation status only
#   ./scripts/install_eda_engines.sh --force   # Force reinstall/rebuild all 3 engines
# ==============================================================================
set -euo pipefail

LOCAL_BIN="${HOME}/.local/bin"
EDA_ROOT="${HOME}/.local/eda"
MAMBA_ROOT="${EDA_ROOT}/mamba"
MAMBA_BIN="${MAMBA_ROOT}/bin/micromamba"
EDA_ENV="${MAMBA_ROOT}/envs/eda"
SRC_DIR="${EDA_ROOT}/src"

NGSPICE_VER="47"
NGSPICE_TARBALL="ngspice-${NGSPICE_VER}.tar.gz"
NGSPICE_URL="https://sourceforge.net/projects/ngspice/files/ng-spice-rework/${NGSPICE_VER}/${NGSPICE_TARBALL}/download"

CHECK_ONLY=0
FORCE=0
for arg in "$@"; do
    case "$arg" in
        --check) CHECK_ONLY=1 ;;
        --force) FORCE=1 ;;
        -h|--help)
            sed -n '2,18p' "$0"
            exit 0
            ;;
        *)
            echo "Unknown option: $arg (use --check, --force, or --help)" >&2
            exit 2
            ;;
    esac
done

# Always include ~/.local/bin and ~/.local/eda paths during probe
export PATH="${LOCAL_BIN}:${EDA_ROOT}/bin:${EDA_ENV}/bin:${PATH}"

# ── Helper Formatting ─────────────────────────────────────────────────────────
info()  { printf "\033[1;34m[INFO]\033[0m  %s\n" "$*"; }
ok()    { printf "\033[1;32m[OK]\033[0m    %s\n" "$*"; }
warn()  { printf "\033[1;33m[WARN]\033[0m  %s\n" "$*"; }
err()   { printf "\033[1;31m[ERR]\033[0m   %s\n" "$*" >&2; }

detect_platform() {
    local os arch
    os="$(uname -s)"
    arch="$(uname -m)"
    case "${os}/${arch}" in
        Darwin/arm64)  echo "osx-arm64" ;;
        Darwin/x86_64) echo "osx-64" ;;
        Linux/x86_64)  echo "linux-64" ;;
        Linux/aarch64|Linux/arm64) echo "linux-aarch64" ;;
        *)
            err "Unsupported platform: ${os}/${arch}"
            exit 1
            ;;
    esac
}

detect_ncpu() {
    if command -v sysctl >/dev/null 2>&1; then
        sysctl -n hw.ncpu 2>/dev/null || echo 4
    elif command -v nproc >/dev/null 2>&1; then
        nproc 2>/dev/null || echo 4
    else
        echo 4
    fi
}

check_status() {
    echo "========================================================================"
    echo " ROM-3D Studio V4.5 — Native Multi-Physics Engine & Toolchain Status"
    echo "========================================================================"
    local missing=0

    if command -v ccx >/dev/null 2>&1; then
        local v
        v="$( (ccx -v 2>&1 || true) | awk '/Version|CalculiX/ {print; exit}' )"
        ok "CalculiX (ccx) : $(command -v ccx) — ${v:-installed}"
    else
        warn "CalculiX (ccx) : NOT FOUND (will fall back to built-in 48x48 FDM)"
        missing=$((missing + 1))
    fi

    if command -v verilator >/dev/null 2>&1; then
        local v
        v="$( (verilator --version 2>&1 || true) | awk 'NR==1 {print; exit}' )"
        ok "Verilator      : $(command -v verilator) — ${v:-installed}"
    else
        warn "Verilator      : NOT FOUND (will fall back to built-in BCH Monte-Carlo)"
        missing=$((missing + 1))
    fi

    if command -v ngspice >/dev/null 2>&1; then
        local v
        v="$( (ngspice --version 2>&1 || true) | awk '/ngspice-/ {print; exit}' )"
        ok "ngspice        : $(command -v ngspice) — ${v:-installed}"
    else
        warn "ngspice        : NOT FOUND (will fall back to built-in 200N MNA solver)"
        missing=$((missing + 1))
    fi

    if command -v codex >/dev/null 2>&1; then
        local v
        v="$( (codex --version 2>&1 || true) | awk 'NR==1 {print; exit}' )"
        ok "OpenAI Codex   : $(command -v codex) — ${v:-installed}"
    else
        warn "OpenAI Codex   : NOT FOUND (optional — app supports Offline EDA Mode)"
        echo "                 Install optional CLI: npm install -g @openai/codex && codex login"
    fi

    if command -v cargo >/dev/null 2>&1; then
        ok "Rust / Cargo   : $(command -v cargo) — $(cargo --version)"
    else
        warn "Rust / Cargo   : NOT FOUND (install from https://rustup.rs)"
    fi
    echo "========================================================================"
    return $missing
}

if [[ "$CHECK_ONLY" -eq 1 ]]; then
    check_status || true
    exit 0
fi

PLATFORM="$(detect_platform)"
NCPU="$(detect_ncpu)"
info "Detected platform: ${PLATFORM} (${NCPU} CPU threads)"
info "Install root     : ${EDA_ROOT} (symlinks in ${LOCAL_BIN}, ZERO sudo required)"

mkdir -p "${LOCAL_BIN}" "${EDA_ROOT}/bin" "${MAMBA_ROOT}/bin" "${SRC_DIR}"

# ── Step 1: Bootstrap standalone micromamba (zero sudo) ───────────────────────
ensure_micromamba() {
    if [[ -x "${MAMBA_BIN}" && "$FORCE" -eq 0 ]]; then
        ok "micromamba already present: ${MAMBA_BIN}"
        return 0
    fi
    info "Downloading standalone micromamba (${PLATFORM})..."
    local url="https://micro.mamba.pm/api/micromamba/${PLATFORM}/latest"
    curl -fsSL "$url" | tar -xvj -C "${MAMBA_ROOT}" bin/micromamba >/dev/null
    chmod +x "${MAMBA_BIN}"
    ok "Installed micromamba -> ${MAMBA_BIN}"
}

# ── Step 2: Install CalculiX (ccx) + Verilator from conda-forge ───────────────
NEED_CCX=0
NEED_VERILATOR=0
if [[ "$FORCE" -eq 1 ]] || ! command -v ccx >/dev/null 2>&1; then
    NEED_CCX=1
fi
if [[ "$FORCE" -eq 1 ]] || ! command -v verilator >/dev/null 2>&1; then
    NEED_VERILATOR=1
fi

if [[ "$NEED_CCX" -eq 1 || "$NEED_VERILATOR" -eq 1 ]]; then
    ensure_micromamba
    PKGS=()
    [[ "$NEED_CCX" -eq 1 ]] && PKGS+=("calculix")
    [[ "$NEED_VERILATOR" -eq 1 ]] && PKGS+=("verilator")

    info "Installing ${PKGS[*]} from conda-forge into ${EDA_ENV}..."
    if [[ -d "${EDA_ENV}" ]]; then
        "${MAMBA_BIN}" install -y -r "${MAMBA_ROOT}" -p "${EDA_ENV}" -c conda-forge "${PKGS[@]}"
    else
        "${MAMBA_BIN}" create -y -r "${MAMBA_ROOT}" -p "${EDA_ENV}" -c conda-forge "${PKGS[@]}"
    fi

    if [[ -x "${EDA_ENV}/bin/ccx" ]]; then
        ln -sf "${EDA_ENV}/bin/ccx" "${LOCAL_BIN}/ccx"
        ok "Linked ccx -> ${LOCAL_BIN}/ccx"
    fi

    if [[ -x "${EDA_ENV}/bin/verilator" ]]; then
        # Wrapper ensures Verilator always finds its bundled verilator_bin & perl helpers
        cat > "${LOCAL_BIN}/verilator" <<EOF
#!/bin/sh
export PATH="${EDA_ENV}/bin:\$PATH"
exec "${EDA_ENV}/bin/verilator" "\$@"
EOF
        chmod +x "${LOCAL_BIN}/verilator"
        if [[ -x "${EDA_ENV}/bin/verilator_bin" ]]; then
            ln -sf "${EDA_ENV}/bin/verilator_bin" "${LOCAL_BIN}/verilator_bin"
        fi
        ok "Installed verilator wrapper -> ${LOCAL_BIN}/verilator"
    fi
else
    ok "CalculiX (ccx) and Verilator already installed — skipping (use --force to reinstall)"
fi

# ── Step 3: Build & install ngspice-47 from official source (zero sudo) ───────
NEED_NGSPICE=0
if [[ "$FORCE" -eq 1 ]] || ! command -v ngspice >/dev/null 2>&1; then
    NEED_NGSPICE=1
fi

if [[ "$NEED_NGSPICE" -eq 1 ]]; then
    if ! command -v cc >/dev/null 2>&1 || ! command -v make >/dev/null 2>&1; then
        warn "C compiler / make not found; trying conda-forge ngspice fallback..."
        ensure_micromamba
        "${MAMBA_BIN}" install -y -r "${MAMBA_ROOT}" -p "${EDA_ENV}" -c conda-forge ngspice
        ln -sf "${EDA_ENV}/bin/ngspice" "${LOCAL_BIN}/ngspice"
        ok "Linked conda-forge ngspice -> ${LOCAL_BIN}/ngspice"
    else
        info "Downloading official ngspice-${NGSPICE_VER} source tarball..."
        local_tar="${SRC_DIR}/${NGSPICE_TARBALL}"
        if [[ ! -s "${local_tar}" || "$FORCE" -eq 1 ]]; then
            curl -fL --retry 3 "${NGSPICE_URL}" -o "${local_tar}"
        fi
        rm -rf "${SRC_DIR}/ngspice-${NGSPICE_VER}"
        tar -xzf "${local_tar}" -C "${SRC_DIR}"

        info "Configuring & building ngspice-${NGSPICE_VER} (KLU + XSPICE + CIDER, ${NCPU} threads)..."
        (
            cd "${SRC_DIR}/ngspice-${NGSPICE_VER}"
            ./configure \
                --prefix="${EDA_ROOT}" \
                --disable-debug \
                --enable-cider \
                --enable-xspice \
                --enable-klu \
                --with-ngshared=no \
                --disable-openmp \
                --with-readline=no \
                --with-editline=no \
                --without-x
            make -j"${NCPU}"
            make install
        )
        ln -sf "${EDA_ROOT}/bin/ngspice" "${LOCAL_BIN}/ngspice"
        ok "Built & linked ngspice-${NGSPICE_VER} -> ${LOCAL_BIN}/ngspice"
    fi
else
    ok "ngspice already installed — skipping (use --force to rebuild)"
fi

# ── Step 4: Final Health Report & PATH Hint ───────────────────────────────────
echo ""
check_status || true

case ":${PATH}:" in
    *":${LOCAL_BIN}:"*) ;;
    *)
        echo ""
        warn "${LOCAL_BIN} is not in your shell PATH yet (ROM-3D Studio auto-detects it anyway)."
        echo "To use ccx / ngspice / verilator directly in terminal, add this to ~/.zshrc or ~/.bashrc:"
        echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
        ;;
esac

echo ""
ok "Done! Run the full closed-loop 3-engine verification test with:"
echo "  cd rom-studio && cargo test --lib"
