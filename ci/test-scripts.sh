#!/usr/bin/env bash
# Prova davvero gli script di BoxStart dentro un container (eseguito come root dalla CI):
# installa le voci, controlla che risultino installate, ne rimuove alcune e
# controlla che risultino rimosse. Uso: test-scripts.sh INSTALLA VERIFICA RIMUOVI
set -u
INSTALL="$1"
CHECK="$2"
REMOVE="$3"
export BOXSTART_LANG=it
BS=(boxstart --offline --no-snapshot -y)
fail=0

echo "::group::Versione e catalogo"
boxstart --version
boxstart --offline --list
echo "::endgroup::"

echo "::group::Installazione: $INSTALL"
"${BS[@]}" --install "$INSTALL" | tee /tmp/install.log || fail=1
echo "::endgroup::"
grep '^✖' /tmp/install.log | sed 's/^/::error::installazione — /'

echo "::group::Verifica"
boxstart --offline --check "$CHECK" | tee /tmp/check.log
echo "::endgroup::"
while read -r id st; do
  [ "$st" = installato ] || { echo "::error::$id non risulta installato ($st)"; fail=1; }
done < /tmp/check.log

echo "::group::Rimozione: $REMOVE"
"${BS[@]}" --remove "$REMOVE" | tee /tmp/remove.log || fail=1
echo "::endgroup::"
grep '^✖' /tmp/remove.log | sed 's/^/::error::rimozione — /'
for id in ${REMOVE//,/ }; do
  if boxstart --offline --check "$id" >/dev/null; then
    echo "::error::$id risulta ancora installato dopo la rimozione"
    fail=1
  fi
done

[ $fail = 0 ] && echo "✔ Tutti gli script funzionano" || echo "✖ Alcuni script non funzionano"
exit $fail
