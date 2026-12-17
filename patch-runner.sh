#!/usr/bin/env bash

# This script is for making patch mods for geometry rays.
# This is not meant to be an actual system like the lua api (which is basically useless)
# I'm just adding this for fun since its a tiny change that will go un-noticed

# If you're making a mod just make your changes and then run git diff > whatever.patch
# Or to make your mod cleaner split it up into multiple patch files for different things and put them all in one dir
# Do that with git diff file-here.rs > partofamod.patch

# If patches build on each other, add an order.json to the folder listing them in order

# If you're running a mod just put it in the georays directory and run this file with the mod folder/file

# This works by applying the .patch files to the games code
# And then compiling and running the modified game code
# Then once you close your game it removes the patches from the code
# It kinda seems like your running a mod but its pretty much just source code changes instead of runtime stuff

# I made this because the lua api is genuinely the most useless thing to ever exist.
# And honestly I dont really feel like improving it
# Its not like anyone is gonna use this or the lua api anyway

# Also yes this script was made pretty much entirely by ai but idrc
# Its just a random thing I wanted to mess with

# Btw please add a version.json file to your mod folder
# Its not actually referenced anywhere in this script and it isnt needed but it would be nice
# Especially so people know what game version or commit to be running the mod on
# If the mod is for a commit between full releases set game-version as the commit id
# If the mod is for an actual full game version set it as 1.6.0 or 1.6.1 or whatever its made for
# Example:

# {
#     "game-version": "5fc3f26",
#     "mod-version": "1.0.0"
# }

# Parse arguments
MODE=run
ARGS=()
for arg in "$@"; do
    case "$arg" in
        -b|--build) MODE=build ;;
        *) ARGS+=("$arg") ;;
    esac
done
set -- "${ARGS[@]}"

# Stop on invalid arguments
if [[ $# -ne 1 ]]; then
    echo "Usage: $0 [-b|--build] /path/to/file.patch|/path/to/patches"
    exit 1
fi

if [[ -f "$1" && "$1" == *.patch ]]; then
    # A single patch file
    PATCHES=("$(realpath "$1")")
elif [[ -d "$1" ]]; then
    # A directory of patches
    PATCH_DIR="$(realpath "$1")"
    ORDER_FILE="$PATCH_DIR/order.json"

    if [[ -f "$ORDER_FILE" ]]; then
        # Load patches in the order order.json lists them.
        # Every quoted string is treated as a path relative to the patch folder,
        # so missing or trailing commas don't matter.
        PATCHES=()
        while IFS= read -r entry; do
            entry="${entry#\"}"
            entry="${entry%\"}"
            patch_path="$PATCH_DIR/$entry"

            if [[ "$entry" != *.patch || ! -f "$patch_path" ]]; then
                echo "Error: order.json lists '$entry', which is not a .patch file in $PATCH_DIR"
                exit 1
            fi

            PATCHES+=("$patch_path")
        done < <(grep -o '"[^"]*"' "$ORDER_FILE")

        if [[ ${#PATCHES[@]} -eq 0 ]]; then
            echo "Error: order.json doesn't list any patches."
            exit 1
        fi

        # Point out patches that will be skipped
        for patch_path in "$PATCH_DIR"/*.patch; do
            [[ -f "$patch_path" ]] || continue
            if ! printf '%s\n' "${PATCHES[@]}" | grep -qxF -- "$patch_path"; then
                echo "Warning: $(basename "$patch_path") is not in order.json, skipping it."
            fi
        done
    else
        # No order.json: find all .patch files
        shopt -s nullglob
        PATCHES=("$PATCH_DIR"/*.patch)

        if [[ ${#PATCHES[@]} -eq 0 ]]; then
            echo "No .patch files found in $PATCH_DIR"
            exit 1
        fi
    fi
else
    echo "Error: $1 is not a .patch file or a directory."
    exit 1
fi

# Make sure we're inside a Cargo project
if [[ ! -f Cargo.toml ]]; then
    echo "Error: Run this script from your Rust project directory."
    exit 1
fi

APPLIED=()

# Reverse all successfully applied patches
cleanup() {
    local status=$?

    trap - EXIT

    echo
    echo "Reverting patches..."

    for ((i=${#APPLIED[@]}-1; i>=0; i--)); do
        patch_file="${APPLIED[$i]}"

        echo "Reverting: $(basename "$patch_file")"

        if ! patch -R -p1 --batch -i "$patch_file"; then
            echo "ERROR: Failed to revert $patch_file"
            status=1
        fi
    done

    echo "Patch cleanup finished."
    exit "$status"
}

trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Apply patches
for patch_file in "${PATCHES[@]}"; do
    echo
    echo "Applying: $(basename "$patch_file")"

    # Check whether the patch can be applied
    if ! patch -p1 --dry-run --batch --forward -i "$patch_file"; then
        echo "ERROR: Patch cannot be applied."
        exit 1
    fi

    # Actually apply it
    if ! patch -p1 --batch --forward -i "$patch_file"; then
        echo "ERROR: Failed to apply patch."
        exit 1
    fi

    APPLIED+=("$patch_file")
done

# Run the game
echo
echo "All patches applied!"
echo "Running cargo $MODE --release..."
echo

cargo "$MODE" --release

# EXIT trap automatically reverts patches