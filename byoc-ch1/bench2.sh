set -e
apt-get update -qq >/dev/null 2>&1
apt-get install -y -qq --no-install-recommends jq >/dev/null 2>&1
cp /runc /usr/local/bin/runc
runc --version
echo "kernel: $(uname -srm)"
mkdir -p /bundle/rootfs && cd /bundle
tar -C rootfs -xzf /alpine.tar.gz
runc spec
jq '.process.terminal=false | .process.args=["/bin/true"]' config.json > c2.json && mv c2.json config.json
for i in $(seq 5); do runc run -b /bundle "warm$i" >/dev/null; done
echo "=== 50 runs: runc run (create+start+exec /bin/true+exit+delete) ==="
for i in $(seq 50); do
  s=$(date +%s%N); runc run -b /bundle "c$i" >/dev/null; e=$(date +%s%N)
  echo "$(( (e-s)/1000000 ))"
done | sort -n | awk '{a[NR]=$1} END {printf "n=%d  min=%d ms  p50=%d ms  p90=%d ms  max=%d ms\n", NR, a[1], a[int(NR*0.5)], a[int(NR*0.9)], a[NR]}'
echo "=== same, but /bin/sh -c exit (measures nothing new, sanity) ==="
jq '.process.args=["/bin/sh","-c","exit"]' config.json > c3.json && mv c3.json config.json
for i in $(seq 30); do
  s=$(date +%s%N); runc run -b /bundle "s$i" >/dev/null; e=$(date +%s%N)
  echo "$(( (e-s)/1000000 ))"
done | sort -n | awk '{a[NR]=$1} END {printf "n=%d  min=%d ms  p50=%d ms  p90=%d ms  max=%d ms\n", NR, a[1], a[int(NR*0.5)], a[int(NR*0.9)], a[NR]}'
