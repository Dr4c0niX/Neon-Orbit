#!/bin/bash
echo '=== Lancement des tests ==='
echo "=== Tests côté client ==="

cd client/
npm run test
cd ..
echo "=== Tests côté serveur ==="
cd server/
cargo test
cd ..

echo "=== Lancement des coverage ==="
echo "=== coverage côté client ==="
cd client/
npm run coverage
cd ..

echo "=== coverage côté serveur ==="
cd server/
cargo tarpaulin --out Html
cd ..

echo "=== Tous les coverage sont terminés ==="