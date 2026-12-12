#!/bin/sh
# Récupère le jeu (chapitre 9 du livre « The Impatient Programmer's Guide to Bevy and
# Rust », licence MIT) au commit testé et y applique le branchement Playbench.
set -e
cd "$(dirname "$0")"
REPO=https://github.com/jamesfebin/ImpatientProgrammerBevyRust
COMMIT=37b5849327984c4378498d875e3c428bacb25c0c
[ -d jeu ] && { echo "jeu/ existe déjà"; exit 0; }
git init -q src-amont && git -C src-amont fetch -q --depth 1 "$REPO" "$COMMIT"
git -C src-amont checkout -q FETCH_HEAD
cp -r src-amont/chapter9 jeu && cp src-amont/LICENSE jeu/LICENSE-MIT && rm -rf src-amont
git -C jeu init -q && git -C jeu add -A && git -C jeu -c user.name=amont -c user.email=amont@local commit -qm amont
git -C jeu apply ../playbench.patch
echo "Prêt : cd games/rpg-externe/jeu && BEVY_ASSET_ROOT=\$PWD cargo run -- --playbench ../scenarios/01_charge.rhai"
