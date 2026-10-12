set -e
apt-get update -qq >/dev/null 2>&1
apt-get install -y -qq --no-install-recommends jq >/dev/null 2>&1
cp /runc /usr/local/bin/runc
mkdir -p /bundle/rootfs && cd /bundle
tar -C rootfs -xzf /alpine.tar.gz
runc spec
echo "=== config.json: size and top-level shape ==="
wc -c config.json
jq 'keys' config.json
echo "=== namespaces the default spec asks for ==="
jq '.linux.namespaces' config.json
echo "=== how many syscalls in the default seccomp block? ==="
jq '.linux.seccomp // "none"' config.json
echo "=== run it, then look at state ==="
jq '.process.terminal=false | .process.args=["/bin/sleep","30"]' config.json > c2.json && mv c2.json config.json
runc run -d -b /bundle demo >/dev/null
runc state demo
runc list
runc delete -f demo
