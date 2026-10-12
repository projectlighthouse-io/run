set -e
apt-get update -qq >/dev/null 2>&1
apt-get install -y -qq --no-install-recommends jq procps >/dev/null 2>&1
cp /runc /usr/local/bin/runc
mkdir -p /bundle/rootfs && cd /bundle
tar -C rootfs -xzf /alpine.tar.gz
runc spec
jq '.process.terminal=false | .process.args=["/bin/sleep","600"]' config.json > c2.json && mv c2.json config.json
free -m | head -2
echo "=== starting 100 containers ==="
s=$(date +%s%N)
for i in $(seq 100); do runc run -d -b /bundle "d$i" >/dev/null 2>&1; done
e=$(date +%s%N)
echo "100 containers started in $(( (e-s)/1000000 )) ms"
echo "running: $(runc list -q | wc -l)"
echo "=== total RSS of the 100 sleep processes ==="
ps -eo rss,comm --no-headers | awk '$2=="sleep" {n++; t+=$1} END {printf "n=%d  total RSS=%d kB  mean=%.1f kB\n", n, t, t/n}'
free -m | head -2
echo "=== teardown ==="
for i in $(seq 100); do runc delete -f "d$i" >/dev/null 2>&1 || true; done
