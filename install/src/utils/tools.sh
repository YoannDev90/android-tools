#!/usr/bin/env bash
tool_id() { # tool id or binary alias -> catalog id
        local i=0
        while [ "$i" -lt "${#TOOLS[@]}" ]; do
                if [ "${TOOLS[$i]}" = "$1" ] || [ "${BINS[$i]}" = "$1" ]; then
                        printf '%s' "${TOOLS[$i]}"
                        return 0
                fi
                i=$((i + 1))
        done
        printf '%s' "$1"
}

tool_bin() { # tool id -> installed binary name
        local i=0
        while [ "$i" -lt "${#TOOLS[@]}" ]; do
                if [ "${TOOLS[$i]}" = "$1" ]; then
                        printf '%s' "${BINS[$i]:-$1}"
                        return 0
                fi
                i=$((i + 1))
        done
        printf '%s' "$1"
}

is_installed() { [ -x "$BIN_DIR/$(tool_bin "$1")" ]; }

known_tool() {
	local i=0
	while [ "$i" -lt "${#TOOLS[@]}" ]; do
		if [ "${TOOLS[$i]}" = "$1" ] || [ "${BINS[$i]}" = "$1" ]; then
			return 0
		fi
		i=$((i + 1))
	done
	return 1
}

list_has() { # $1 in INSTALLED
	local t
	for t in ${INSTALLED[@]+"${INSTALLED[@]}"}; do
		if [ "$t" = "$1" ]; then
			return 0
		fi
	done
	return 1
}

installed_list() {
	INSTALLED=()
	local i=0 t
	while [ "$i" -lt "${#S_TOOL[@]}" ]; do
		t="${S_TOOL[$i]}"
		if is_installed "$t" && ! list_has "$t"; then
			INSTALLED[${#INSTALLED[@]}]="$t"
		fi
		i=$((i + 1))
	done
	for t in ${TOOLS[@]+"${TOOLS[@]}"}; do
		if is_installed "$t" && ! list_has "$t"; then
			INSTALLED[${#INSTALLED[@]}]="$t"
		fi
	done
}

installed_version() { # tool
	local idx ver="" bin
	idx="$(state_index "$1" || true)"
	if [ -n "$idx" ]; then
		ver="${S_VER[$idx]}"
	fi
	bin="$(tool_bin "$1")"
	if [ -z "$ver" ] || [ "$ver" = "unknown" ]; then
		ver="$("$BIN_DIR/$bin" --version 2>/dev/null | sed -n 's/.* \([0-9][0-9.]*\).*/\1/p' | sed -n '1p' || true)"
	fi
	printf '%s' "${ver:-unknown}"
}

# ------------------------------------------------------------ install/update
