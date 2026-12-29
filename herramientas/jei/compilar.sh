#!/bin/bash
# buildj.sh SRC NAME : copia de laboratorio con las mismas líneas serde que JEI, y compila.
set -e
rm -rf /home/user/lab/jj/src/$2; mkdir -p /home/user/lab/jj/src; cp -r $1 /home/user/lab/jj/src/$2
cd /home/user/lab/jj/src/$2
sed -i '/^serde/d' Cargo.toml
sed -i 's/^\[dependencies\]$/[dependencies]\nserde = { version = "1", features = ["derive"] }\nserde_json = "1"/' Cargo.toml
/home/user/lab/scripts/build.sh /home/user/lab/jj/src/$2 $2
