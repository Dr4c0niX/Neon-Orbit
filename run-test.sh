#!/bin/bash

echo "=== Tests côté client ==="
cd client/
npm run coverage
cd ../1

echo "=== Tests côté serveur ==="
cd server/
cargo tarpaulin --out Html
cd ..

echo "=== Tous les tests sont terminés ==="