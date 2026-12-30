# sincubo.sh OUT : compila lo convertido quitando lo que nombra el cubo
source /home/user/lab/env.sh; export SUNRISE_SDK_BASE=$LAB/sdk SUNRISE_SDK_TRUSTED_KEY=$(cat $LAB/sdk/developer-key.pub); S=/tmp/claude-0/s/232115658983/scratchpad
cd $1/carry; grep -rl 'simpleores:copper_bucket' data | grep -E 'loot_table|recipe|tags|advancement|criteria' | xargs -r rm -f
grep -rl . data/simpleores/loot_modifiers 2>/dev/null | while read f; do t=$(grep -o '"table": "[^"]*' $f | cut -d'"' -f4 | sed 's/:/\/loot_table\//'); [ -f data/$t.json ] || rm $f; done
timeout 280 $S/starling/target/debug/cargo-sunrise-mod sunrise-mod build > $1/examen.txt 2>&1; L=$(grep -o '/[^ ]*/game-lock/[0-9a-f]*\.lock' $1/examen.txt | head -1)
[ -n "$L" ] && mkdir -p $(dirname $L) && cp $S/starling/Cargo.lock $L && timeout 280 $S/starling/target/debug/cargo-sunrise-mod sunrise-mod build > $1/examen.txt 2>&1
grep -E '^error|^Built' -A7 $1/examen.txt | cut -c1-200 | head -${2:-70}
