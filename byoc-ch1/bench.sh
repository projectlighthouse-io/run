set -e
apt-get update -qq >/dev/null 2>&1
apt-get install -y -qq --no-install-recommends runc jq >/dev/null 2>&1
runc --version
uname -m
mkdir -p /bundle/rootfs
cd /bundle
tar -C rootfs -xzf /alpine.tar.gz
runc spec
jq '.process.terminal=false | .process.args=["/bin/true"]' config.json > c2.json && mv c2.json config.json
echo "=== warmup ==="
runc run -b /bundle warm && echo ok
echo "=== 20 runs of: runc run <bundle with /bin/true> ==="
for i in $(seq 20); do
  s=$(date +%s%N)
  runc run -b /bundle "c$i" >/dev/null
  e=$(date +%s%N)
  echo "$(( (e-s)/1000000 )) ms"
done
