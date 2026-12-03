#!/bin/bash
# GitHub の計算機で、Showdown（2026-12-02 の 0f3a631、M-D対応）と対戦エンジンを用意する
set -e
mkdir -p ps && cd ps
git init -q
git remote add origin https://github.com/smogon/pokemon-showdown.git
git fetch -q --depth 1 origin 0f3a6311e52307afefa747904300ad109e3d5a45
git checkout -q FETCH_HEAD
npm ci --no-audit --no-fund
node build
cd ../pebench && cargo build --release --bin pegame
nproc
