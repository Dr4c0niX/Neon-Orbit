#!/bin/bash

# Configuration
API_URL="http://localhost:8080"
TIMESTAMP=$(date +%s)

# Utilisateur 1 (Propriétaire)
USER1_NAME="owner_$TIMESTAMP"
USER1_EMAIL="owner_$TIMESTAMP@test.com"
USER1_PASS="password123"

# Utilisateur 2 (Membre)
USER2_NAME="member_$TIMESTAMP"
USER2_EMAIL="member_$TIMESTAMP@test.com"
USER2_PASS="password123"

# Couleurs
GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m'

echo "==================================================="
echo "   DÉBUT DES TESTS ROUTES API (MEMBERS & LINKS)"
echo "==================================================="

# ---------------------------------------------------------
# 1. PRÉPARATION (Auth & Serveur)
# ---------------------------------------------------------
echo -e "\n--- 1. PRÉPARATION ---"

# 1.1 Inscription/Connexion Owner
curl -s -X POST "$API_URL/auth/signup" -H "Content-Type: application/json" \
     -d "{\"username\": \"$USER1_NAME\", \"email\": \"$USER1_EMAIL\", \"password\": \"$USER1_PASS\"}" > /dev/null
RESPONSE=$(curl -s -X POST "$API_URL/auth/login" -H "Content-Type: application/json" \
     -d "{\"email\": \"$USER1_EMAIL\", \"password\": \"$USER1_PASS\"}")
TOKEN_OWNER=$(echo $RESPONSE | jq -r '.token')

if [ "$TOKEN_OWNER" == "null" ]; then echo -e "${RED}Erreur login Owner${NC}"; exit 1; fi
echo -e "${GREEN}Owner connecté${NC}"

# 1.2 Inscription/Connexion Membre
curl -s -X POST "$API_URL/auth/signup" -H "Content-Type: application/json" \
     -d "{\"username\": \"$USER2_NAME\", \"email\": \"$USER2_EMAIL\", \"password\": \"$USER2_PASS\"}" > /dev/null
RESPONSE=$(curl -s -X POST "$API_URL/auth/login" -H "Content-Type: application/json" \
     -d "{\"email\": \"$USER2_EMAIL\", \"password\": \"$USER2_PASS\"}")
TOKEN_MEMBER=$(echo $RESPONSE | jq -r '.token')
USER2_ID=$(curl -s -X GET "$API_URL/me" -H "Authorization: Bearer $TOKEN_MEMBER" | jq -r '.id')

if [ "$TOKEN_MEMBER" == "null" ]; then echo -e "${RED}Erreur login Member${NC}"; exit 1; fi
echo -e "${GREEN}Membre connecté${NC}"

# 1.3 Création Serveur
RESPONSE=$(curl -s -X POST "$API_URL/servers" \
     -H "Authorization: Bearer $TOKEN_OWNER" \
     -H "Content-Type: application/json" \
     -d "{\"name\": \"Server_Test_$TIMESTAMP\", \"icon_url\": null}")
SERVER_ID=$(echo $RESPONSE | jq -r '.id')
echo -e "Serveur créé : ${GREEN}$SERVER_ID${NC}"


# ---------------------------------------------------------
# 2. TESTS MEMBRES (member_route.rs)
# ---------------------------------------------------------
echo -e "\n--- 2. TESTS ROUTES MEMBRES ---"

# JOIN
echo -n "Test JOIN Server (User 2)... "
JOIN_RESP=$(curl -s -X POST "$API_URL/servers/$SERVER_ID/join" \
    -H "Authorization: Bearer $TOKEN_MEMBER")
STATUS_JOIN=$(echo $JOIN_RESP | jq -r '.user_id')

if [ "$STATUS_JOIN" == "$USER2_ID" ]; then
    echo -e "${GREEN}OK${NC}"
else
    echo -e "${RED}FAIL ($JOIN_RESP)${NC}"
fi

# LIST
echo -n "Test LIST Members... "
LIST_RESP=$(curl -s -X GET "$API_URL/servers/$SERVER_ID/members" \
    -H "Authorization: Bearer $TOKEN_OWNER")
COUNT=$(echo $LIST_RESP | jq '.members | length')

if [ "$COUNT" -ge 2 ]; then
    echo -e "${GREEN}OK ($COUNT membres)${NC}"
else
    echo -e "${RED}FAIL (Count: $COUNT)${NC}"
fi

# UPDATE ROLE
echo -n "Test UPDATE Role (Promotion)... "
ROLE_RESP=$(curl -s -X PUT "$API_URL/servers/$SERVER_ID/members/$USER2_ID" \
     -H "Authorization: Bearer $TOKEN_OWNER" \
     -H "Content-Type: application/json" \
     -d "{\"role\": 2}")
NEW_ROLE=$(echo $ROLE_RESP | jq -r '.role')

if [ "$NEW_ROLE" -eq 2 ]; then
    echo -e "${GREEN}OK (Role updated to 2)${NC}"
else
    echo -e "${RED}FAIL ($ROLE_RESP)${NC}"
fi

# LEAVE
echo -n "Test LEAVE Server... "
LEAVE_RESP=$(curl -s -X DELETE "$API_URL/servers/$SERVER_ID/leave" \
     -H "Authorization: Bearer $TOKEN_MEMBER")
MSG=$(echo $LEAVE_RESP | jq -r '.message')

if [[ "$MSG" == *"succès"* ]]; then
    echo -e "${GREEN}OK${NC}"
else
    echo -e "${RED}FAIL ($LEAVE_RESP)${NC}"
fi



# ---------------------------------------------------------
# AJOUT TEST KICK (Re-join nécessaire car il vient de quitter)
# ---------------------------------------------------------

# On fait revenir le membre discrètement pour pouvoir le kicker
curl -s -X POST "$API_URL/servers/$SERVER_ID/join" -H "Authorization: Bearer $TOKEN_MEMBER" > /dev/null

echo -n "Test KICK Member (by Owner)... "
KICK_RESP=$(curl -s -X DELETE "$API_URL/servers/$SERVER_ID/members/$USER2_ID" \
     -H "Authorization: Bearer $TOKEN_OWNER")
KICK_MSG=$(echo $KICK_RESP | jq -r '.message')

if [[ "$KICK_MSG" == *"succès"* ]]; then
    echo -e "${GREEN}OK${NC}"
else
    echo -e "${RED}FAIL ($KICK_RESP)${NC}"
fi


# ---------------------------------------------------------
# 3. TESTS LINKS (link_route.rs)
# ---------------------------------------------------------
echo -e "\n--- 3. TESTS ROUTES LINKS ---"

# CREATE LINK
echo -n "Test CREATE Link... "
LINK_RESP=$(curl -s -X POST "$API_URL/servers/$SERVER_ID/links" \
     -H "Authorization: Bearer $TOKEN_OWNER" \
     -H "Content-Type: application/json" \
     -d "{\"duration\": 3600}")
LINK_ID=$(echo $LINK_RESP | jq -r '.id')

if [ "$LINK_ID" != "null" ] && [ ! -z "$LINK_ID" ]; then
    echo -e "${GREEN}OK ($LINK_ID)${NC}"
else
    echo -e "${RED}FAIL ($LINK_RESP)${NC}"
fi

# GET LIST
echo -n "Test LIST Links... "
LIST_LINKS=$(curl -s -X GET "$API_URL/servers/$SERVER_ID/links" \
     -H "Authorization: Bearer $TOKEN_OWNER")
LINK_COUNT=$(echo $LIST_LINKS | jq 'length')

if [ "$LINK_COUNT" -gt 0 ]; then
    echo -e "${GREEN}OK ($LINK_COUNT liens)${NC}"
else
    echo -e "${RED}FAIL ($LIST_LINKS)${NC}"
fi

# DELETE LINK
echo -n "Test DELETE Link... "
HTTP_CODE=$(curl -s -o /dev/null -w "%{http_code}" -X DELETE "$API_URL/links/$LINK_ID" \
     -H "Authorization: Bearer $TOKEN_OWNER")

if [ "$HTTP_CODE" -eq 204 ]; then
    echo -e "${GREEN}OK${NC}"
else
    echo -e "${RED}FAIL (Code: $HTTP_CODE)${NC}"
fi

# ---------------------------------------------------------
# FIN
# ---------------------------------------------------------
echo -e "\nNettoyage (Delete Server)..."
curl -s -X DELETE "$API_URL/servers/$SERVER_ID" -H "Authorization: Bearer $TOKEN_OWNER" > /dev/null

echo "==================================================="
echo -e "${GREEN}FIN DES TESTS${NC}"
echo "==================================================="