set -e
apt-get update -qq >/dev/null 2>&1 && apt-get install -y -qq --no-install-recommends jq >/dev/null 2>&1
cp /runc /usr/local/bin/runc
mkdir -p /b && cd /b && runc spec
jq '{ociVersion, process: {terminal: .process.terminal, user: .process.user, args: .process.args, cwd: .process.cwd, capabilities: (.process.capabilities.bounding|length), noNewPrivileges: .process.noNewPrivileges}, root, hostname, mounts: (.mounts|length), namespaces: (.linux.namespaces|map(.type))}' config.json
echo "=== mount destinations ==="
jq -r '.mounts[].destination' config.json | tr '\n' ' '
echo
echo "=== maskedPaths ==="
jq -r '.linux.maskedPaths[]' config.json | tr '\n' ' '
