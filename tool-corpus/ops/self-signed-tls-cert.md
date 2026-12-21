# Tool: self-signed-tls-cert

> Project-agnostic capability notes, kept in the seed's tool corpus
> (`tool-corpus/README.md`). Orientation for a reusable tool, small enough to
> adopt whole. For **internal/throwaway** use only, never a public-facing
> endpoint.

## 0. Identity

- **Category:** ops
- **Name:** self-signed-tls-cert
- **Language / runtime:** bash + `openssl` (OpenSSL, or the LibreSSL build a
  stock macOS ships: the skeleton reads certificates through `x509 -text` and
  writes extensions through a generated config, which both accept)
- **Stability:** **portable**: a self-contained generator

## 1. What it does

Idempotently generates a self-signed TLS key/cert pair for internal, local, or
throwaway use (dev TLS, an internal service-to-service link, a test endpoint). It
exists to stop the recurring "why does the client reject my cert?" cycle by
encoding the one detail people forget, and to be safely re-runnable: it does not
regenerate an existing cert unless forced. A second mode issues the server cert
from a project CA instead (§3, "CA-backed mode").

## 2. Interface & invocation

```sh
gen-cert.sh <host-identity> [--force]
#   host-identity: the name or address the cert is issued for; an address
#                  becomes an IP: SAN, a name a DNS: SAN
#   --force:       regenerate even if a cert already exists; it must be the
#                  second argument, the script reads no other position
#   EXTRA_SAN:     more SAN entries, e.g. "DNS:localhost,IP:127.0.0.1"
#   OUT_DIR:       where tls.crt and tls.key go (default: .)
```

- **Inputs:** the target host identity; optional `EXTRA_SAN`; optional
  `--force`; the output directory.
- **Outputs:** a private key (mode `600`) and a self-signed certificate (mode
  `644`) in a directory the tool creates `700`; then the SAN set, `notAfter`
  and the SHA-256 fingerprint. The key is never printed. A keep message when a
  valid pair with the same name set already exists.
- **Exit codes:** 0 generated, or kept because the existing pair is valid and
  carries exactly the requested names; 1 an existing pair is refused (half a
  pair, an unreadable file, a key that does not match the cert, an expired
  cert, a **different** name set) and `--force` was not given; 2 a malformed
  SAN entry; 3 `openssl` failed (its stderr is shown, prefixed) or a mode
  could not be set.
- **Preconditions:** `openssl` on PATH; write access to the output directory.

## 3. Approach / algorithm

- **Put the host identity in BOTH the CN and the `subjectAltName`.** This is the
  durable, load-bearing detail: **modern TLS clients ignore a CN-only certificate**
  and validate the name against the SAN. A cert with the name only in the CN will
  be rejected by current browsers and many libraries even though it "looks right".
  Set the SAN (`DNS:<host>`, or `IP:<addr>` for a bare address).
- **Keep or refuse an existing pair, never regenerate it on a redeploy.** A
  valid pair is kept. The run refuses, writing nothing, on half a pair, an
  unreadable file, a key whose public key differs from the cert's
  (`openssl x509 -noout -pubkey` against `openssl pkey -pubout`), an expired
  cert (`-checkend 0`), or a SAN set that differs from the requested one, and
  it prints both sets. It warns, and keeps the pair, when the cert expires
  within 30 days (`-checkend 2592000`). Every refusal carries the same remedy:
  move the directory aside (never delete it) and run again, or pass `--force`.
  Re-running the deploy must not silently mint a new cert (which breaks peers
  that already trust the old one), and it must not report "exists, skipping"
  as success when the operator asked for a different name. A missing pair is
  not automatically a first start: `skill-corpus/third-party-handover.md`
  (Part A, step 6) says when a redeploy that finds none refuses.
- **Read the SAN portably.** `openssl x509 -noout -ext subjectAltName` is an
  OpenSSL option; observed in practice, the LibreSSL `openssl` a stock macOS
  ships rejects it (`unknown option -ext`). Read the SAN through
  `openssl x509 -noout -text | sed -n '/Subject Alternative Name/{n;p;}'` and
  normalise `IP Address:` to the config's `IP:` before comparing. That read is
  for display and for a pair the tool generated itself. A crafted SAN value
  holding newlines forges lines of the `-text` output, this `sed` line
  included (measured on a synthetic certificate, OpenSSL and LibreSSL), so an
  accept or refuse decision on a certificate from elsewhere reads the leaf's
  DER (`openssl asn1parse`). Isolate the first PEM block first: on a
  multi-certificate file `asn1parse` reads only the first one, and its exit
  status differs (1 on LibreSSL 3.3, 0 on OpenSSL 4.0).
- **The key is born private.** Generate under `umask 077`, so no moment exists
  where the key is readable by others; a directory the tool creates is `700`,
  the key `600`, the cert `644`. A `chmod` that fails stops the run naming the
  path, never passes unnoticed.
- **The extension block of a server cert:** `subjectAltName`, then
  `basicConstraints = critical, CA:FALSE`,
  `keyUsage = critical, digitalSignature, keyEncipherment`,
  `extendedKeyUsage = serverAuth` and `subjectKeyIdentifier = hash`.
- **Validate the SAN list.** Configuration supplies `EXTRA_SAN`, and a newline
  in it injects lines into the generated `openssl` config; each entry must
  match `(DNS|IP):<name or address>`.
- **Say what was made, never the key.** Print the SAN set, `notAfter` and the
  SHA-256 fingerprint; capture `openssl` stderr to a temp file and show it
  prefixed when a step fails.

### Choosing the name and the CA for a private-network endpoint

- **Name the endpoint by an internal DNS name**, not a bare IP and not
  mDNS/`.local`. An IP in the SAN ties every issued certificate, every baked-in
  URL and every link already sent to the address: a renumbering forces a
  reissue and breaks links in circulation. Observed in practice, mDNS is
  unreliable on kiosk and embedded clients, and it does not cross a subnet or
  VLAN boundary. A stable address (static, or a DHCP reservation) still sits
  under the DNS record.
- **One name, one trusted root, several edges.** Ports are not part of a SAN
  (RFC 5280, the Subject Alternative Name extension), so one name and one root trusted on each client cover
  services on several ports.
- **Plain HTTP on the private network is not the alternative:** a private
  network is not a trust boundary. The server fails closed when its cert or
  key is absent.
- **Public ACME on a private host: HTTP-01 no, DNS-01 only with public DNS
  control.** "The HTTP-01 challenge can only be done on port 80", reachable
  from the CA, so a host on a private network cannot use it. DNS-01 proves
  control of the domain with a TXT record at `_acme-challenge.<name>` and
  "works if port 80 is unavailable to you": a private host still gets a
  publicly trusted certificate when its name lives in a public zone you can
  write to, and the `_acme-challenge` record can be delegated by CNAME or NS
  to a zone the automation controls. With neither, ACME cannot issue or renew;
  leave no dead renewal path wired (it expires and trains users to click
  through warnings), and use an operator-supplied certificate from an internal
  CA, or the CA-backed mode below.
- **A raw IP with a self-signed cert is a recorded stopgap**, acceptable only
  where internal DNS is unavailable, written down with the condition that ends
  it.

### CA-backed mode

Where clients trust one project CA instead of each server cert, the tool keeps
`ca.crt` / `ca.key` beside `server.crt` / `server.key` and issues from the CA.

- **Reuse predicate for the server cert:** three regular, parseable files; the
  key's public key equals the cert's; the cert verifies against `ca.crt`
  (intermediates allowed); it is valid now and its `notAfter` lies beyond a
  margin; its SAN covers the issuing host (an IP compared as an address, a DNS
  name case-insensitively, a wildcard only as the whole leftmost label and
  matching exactly one label, never through the CN, never a wildcard for an
  IP; a cert with no SAN covers nothing). Otherwise the first failing reason of
  `absent | incomplete | expiring | host_mismatch` is logged and acted on.
- **CA lifecycle:** only `absent` mints a CA. An existing `ca.crt`, an
  operator-supplied one included, is never re-minted: changing it re-provisions
  every client's trust. `expiring` and `host_mismatch` re-sign `server.crt`
  with the existing CA and keep `server.key`; a re-sign without `ca.key` fails
  writing nothing; an operator set without a CA key is reused as it is; a
  server pair without `ca.crt` is never overwritten; CA expiry is reported,
  never fixed by re-minting.
- **Interrupted generation reads as `incomplete`**, which is preferred to a
  rename over bind-mounted files (unreliable).
- **The margin check is the renewal.** Persisting certs exposes the per-run
  regeneration a fixed validity used to hide.
- **One rule names the issuing host.** Every pipeline that shares one cert
  directory takes the issuing host from the same rule, else each run reads
  `host_mismatch`; observed in practice, an earlier version minted a new CA on
  each alternation.
- **Probes trust the project CA file;** skip-verify is not a probe.
- **Inputs that look present and are not:** an unexpanded `$(NAME)` macro or an
  empty value counts as absent; an explicit cert directory that disagrees with
  the declared one fails.

Portable skeleton of the self-signed mode (stack-neutral; run against OpenSSL 3
and LibreSSL 3):

```bash
#!/usr/bin/env bash
set -euo pipefail
umask 077                                   # the key is never born readable by others
HOST="${1:-}"; FORCE="${2:-}"
[ -n "$HOST" ] || { echo "host identity required" >&2; exit 2; }
DIR="${OUT_DIR:-.}"; CRT="$DIR/tls.crt"; KEY="$DIR/tls.key"
ERR="$(mktemp)"; CFG="$(mktemp)"; trap 'rm -f "$ERR" "$CFG"' EXIT
die() { echo "$1" >&2; exit "${2:-1}"; }
ossl_failed() { sed 's/^/  openssl: /' "$ERR" >&2; die "openssl failed: $1" 3; }

# SAN set: the host (IP: for an address, DNS: for a name) plus EXTRA_SAN,
# e.g. EXTRA_SAN="DNS:localhost,IP:127.0.0.1"
if [[ "$HOST" =~ ^[0-9.]+$ || "$HOST" == *:* ]]; then SAN="IP:${HOST}"; else SAN="DNS:${HOST}"; fi
[ -n "${EXTRA_SAN:-}" ] && SAN="${SAN},${EXTRA_SAN}"
case "$SAN" in *[[:space:]]*) die "refusing: whitespace or a newline in the SAN list" 2;; esac
IFS=',' read -ra entries <<< "$SAN"         # validated: a newline would inject config lines
for e in "${entries[@]}"; do
  [[ "$e" =~ ^(DNS|IP):[A-Za-z0-9.:*-]+$ ]] || die "refusing: malformed SAN entry '$e'" 2
done

write_cfg() {  # $1 = CN; the extension block every generated cert carries
  printf '%s\n' '[req]' 'distinguished_name = dn' 'prompt = no' '[dn]' "CN = $1" '[v3]' \
    "subjectAltName = ${SAN}" 'basicConstraints = critical, CA:FALSE' \
    'keyUsage = critical, digitalSignature, keyEncipherment' \
    'extendedKeyUsage = serverAuth' 'subjectKeyIdentifier = hash' > "$CFG"
}
norm() {  # a SAN list as sorted "TYPE:value" lines; openssl prints "IP Address:"
  tr ',' '\n' | sed -e 's/^ *//' -e 's/^IP Address:/IP:/' | grep -v '^$' | sort -u
}
san_of() {  # read through -text: LibreSSL's x509 has no -ext option
  openssl x509 -in "$1" -noout -text 2>/dev/null \
    | sed -n '/Subject Alternative Name/{n;p;}' | norm
}
printed_san() {  # the requested SAN as openssl prints it (IPv6 in its own notation),
  local t rc=0; t="$(mktemp -d)"            # read back from a throwaway cert
  write_cfg probe
  openssl req -x509 -newkey rsa:2048 -nodes -keyout "$t/k" -out "$t/c" -days 1 \
    -config "$CFG" -extensions v3 2>"$ERR" && san_of "$t/c" || rc=$?
  rm -rf "$t"; return "$rc"
}
report() {  # never the key
  echo "  SAN:         $(san_of "$CRT" | paste -sd, -)"
  echo "  notAfter:    $(openssl x509 -in "$CRT" -noout -enddate | cut -d= -f2)"
  echo "  fingerprint: $(openssl x509 -in "$CRT" -noout -fingerprint -sha256 | cut -d= -f2)"
  echo "  (deliver the fingerprint out of band: users compare it before trusting)"
}

if { [ -e "$CRT" ] || [ -e "$KEY" ]; } && [ "$FORCE" != "--force" ]; then
  fix="move $DIR aside (never delete it) and run again, or pass --force"
  [ -f "$CRT" ] && [ -f "$KEY" ] || die "refusing: half a pair in $DIR; $fix"
  [ -r "$CRT" ] && [ -r "$KEY" ] || die "refusing: an unreadable file in $DIR; $fix"
  pub_crt="$(openssl x509 -in "$CRT" -noout -pubkey 2>/dev/null || true)"
  pub_key="$(openssl pkey -in "$KEY" -pubout 2>/dev/null || true)"
  [ -n "$pub_crt" ] && [ "$pub_crt" = "$pub_key" ] || die "refusing: $KEY does not match $CRT; $fix"
  openssl x509 -in "$CRT" -noout -checkend 0 >/dev/null || die "refusing: $CRT has expired; $fix"
  have="$(san_of "$CRT")"
  want="$(printed_san)" || ossl_failed "reading the requested SAN set"
  if [ "$have" != "$want" ]; then
    echo "refusing: $CRT exists with a different name set" >&2
    echo "  existing: $(echo $have)" >&2
    echo "  wanted:   $(echo $want)" >&2
    echo "  pass --force to regenerate (peers that trust the old cert must re-trust)" >&2
    exit 1
  fi
  openssl x509 -in "$CRT" -noout -checkend 2592000 >/dev/null \
    || echo "warning: $CRT expires within 30 days" >&2
  echo "keeping the valid pair in $DIR"; report; exit 0
fi

[ -d "$DIR" ] || mkdir -p -m 700 "$DIR"
write_cfg "$HOST"
openssl req -x509 -newkey rsa:2048 -nodes -sha256 -days 365 -config "$CFG" -extensions v3 \
  -keyout "$KEY.new" -out "$CRT.new" 2>"$ERR" || ossl_failed "generating the pair"
chmod 600 "$KEY.new" || die "cannot set mode 600 on $KEY.new" 3
chmod 644 "$CRT.new" || die "cannot set mode 644 on $CRT.new" 3
mv "$KEY.new" "$KEY"; mv "$CRT.new" "$CRT"  # two renames, not atomic (§5)
echo "generated self-signed cert in $DIR"; report
```

## 4. Portable vs blueprint

- **Portable (use as-is):** the entire generator: the CN+SAN rule, the
  extension block, the keep-or-refuse checks on an existing pair, the portable
  SAN read, the `--force` behavior, `umask 077` and the modes, the printed
  fingerprint. It is pure `openssl`. The CA-backed mode is a blueprint: its
  predicate and lifecycle above are the contract.
- **Fill in:** output paths, key type/size and validity period per policy
  (at most 825 days when Apple clients must trust the cert; the skeleton uses
  365), and the extra names (`EXTRA_SAN`) each deployment mode needs.
- **Adopting note:** `openssl` prints an IPv6 address in its own notation
  (upper case, expanded). The skeleton therefore compares the existing SAN
  set with the requested set as `openssl` prints it, read back from a
  throwaway certificate, so an identical re-run for an IPv6 host skips.

## 5. Pitfalls and sharp edges

- **Generate-if-absent ignores a changed identity input.** A generator that
  only checks whether the file exists keeps the old cert when the operator adds
  a name (a LAN address, a new DNS name), and reports success. Observed in
  practice with a generator that runs in a container's first-start hook and
  keeps the pair in a named volume: a new extra-SAN setting took effect only
  after the volume was removed by hand. The comparison in §3 turns that into a
  refusal that names both sets.
- **A browser's exception for a self-signed cert has a scope, and the engines
  differ:** Firefox keys it by host and port, Chromium by host alone. A page
  that calls an API on a second origin of the same host can then fail in one
  engine only, so serve the API on the same origin as the page. The diagnosis,
  its sources and the same-origin fix are on
  `skill-corpus/same-origin-web-edge.md`.
- **CN-only certs are silently rejected** by modern clients, the single most
  common self-signed-cert failure. The name MUST be in the SAN.
- **Self-signed is for internal/throwaway only.** It is not a substitute for a
  CA-issued cert on anything public-facing; the client must explicitly trust it.
  On a closed network, choose the name and the CA as §3 "Choosing the name and
  the CA for a private-network endpoint" says.
- **Self-signed encrypts but does not authenticate.** A user who accepts the
  browser warning without comparing the fingerprint hands credentials to an
  active interceptor, so the fingerprint is delivered out of band.
- **No HSTS while the cert is self-signed.** HSTS removes the warning's bypass,
  and the policy stays cached after a return to HTTP.
- **Non-idempotent regeneration breaks trust.** Overwriting a cert that peers
  already trust on every deploy causes intermittent handshake failures; keep
  unless `--force`.
- **Two renames are not atomic.** Writing both files through `*.new` and then
  renaming each leaves only the new key when the run is interrupted between
  the renames; the next run reads a key that does not match the cert and
  fails closed.
- **Expiry is only seen at deploy.** The 30-day warning prints when the tool
  runs, so a rarely deployed host expires unnoticed.
- **A shipping transport can delete the pair.** If the pair lives inside a tree
  shipped with `rsync --delete`, exclude it in EVERY transport (rsync, any tar
  fallback, every script twin) and never pass `--delete-excluded`, or the
  first deploy deletes the key; or keep the pair outside the shipped root.
- **Loose key permissions.** The private key must be owner-only (`600`), and
  generated under `umask 077` so it never exists looser.

## 6. Tests that cover it

Cover: the generated cert carries the host in **both** CN and SAN
(`openssl x509 -text` shows the SAN); an address becomes an `IP:` SAN, an IPv6
one included; a second run with the same inputs **skips** with exit 0; a run with a different name set
**refuses** with exit 1 and names both sets; `--force` regenerates; the key file
is mode `600`.

Recorded when the comparison was added (OpenSSL 3, a scratch directory): first
run generated `DNS:app.example.test` (exit 0); the same run again skipped
(exit 0); the same host with `EXTRA_SAN=IP:192.0.2.10` refused and printed
both sets (exit 1); with `--force` it regenerated (exit 0); the next identical
run skipped (exit 0); an address as the host produced `IP Address:192.0.2.20`
and the key was mode `600`. Re-run after the IPv6 and EKU fixes (OpenSSL 3):
the same sequence gave the same exit codes; `::1` and `2001:db8::1` generated
and then skipped on an identical re-run (exit 0); `2001:db8::2` over the
`2001:db8::1` cert refused (exit 1); the cert carries
`TLS Web Server Authentication` as its extended key usage.

- **How to run the tests:** `<the plant's test command for shell tooling>`

## 7. References & neighbours

- **Related tools:** `tool-corpus/testing/http-smoke-suite.md` (its TLS
  assertions check this cert binds); `tool-corpus/ops/env-secret-rotation.md`
  (companion local-credential-material handling).
- **Sources:** distilled from practice; OpenSSL 1.1.1
  manual pages for `req` and `x509`
  (<https://www.openssl.org/docs/man1.1.1/man1/req.html>,
  <https://www.openssl.org/docs/man1.1.1/man1/x509.html>); RFC 5280,
  the Subject Alternative Name extension (no port in a name)
  (<https://www.rfc-editor.org/rfc/rfc5280>); Let's Encrypt,
  "Challenge Types" (HTTP-01 on port 80 only; DNS-01 and its CNAME/NS
  delegation) (<https://letsencrypt.org/docs/challenge-types/>); Apple,
  "Requirements for trusted certificates in iOS 13 and macOS 10.15" (EKU
  `id-kp-serverAuth`, validity of at most 825 days)
  (<https://support.apple.com/en-us/103769>).
- **Skills:** `skill-corpus/same-origin-web-edge.md` (the browser trust scope
  and the same-origin fix).

## 8. Changelog

- 2026-07-16: created by docs-librarian.
- 2026-10-05: enriched by tool-smith. The skip on
  an existing cert now compares the SAN set and refuses on a change; an address
  becomes an `IP:` SAN; `EXTRA_SAN` added. New pitfalls: a changed identity
  input ignored by generate-if-absent, and the browser exception scope that
  breaks a two-origin self-signed deploy.
- 2026-10-05: review fixes. The browser exception-scope pitfall is cut to one
  sentence and a pointer to the skill that owns it. The SAN comparison reads
  the requested set back through `openssl`, so an identical re-run for an IPv6
  host now skips instead of refusing. The skeleton sets `extendedKeyUsage=serverAuth`, as
  the source plant's generator did, and "Fill in" names the 825-day ceiling
  for Apple clients. The usage line says `--force` must be the second
  argument.
- 2026-10-05: the internal-only pitfall now names the closed-network
  alternative (an operator-supplied certificate, a DNS name in the SAN) and
  marks a raw-IP self-signed certificate as a recorded stopgap, by
  docs-librarian.
- 2026-11-20: the SAN is read through `x509 -text` (LibreSSL has no `-ext`)
  and extensions come from a generated config; the key is born under
  `umask 077`; the extension block adds `basicConstraints`, `keyUsage` and
  `subjectKeyIdentifier`; an existing pair is kept or refused on six named
  conditions; the run prints SAN, `notAfter` and fingerprint; new §3
  subsections on choosing the name and the CA for a private-network endpoint
  and on a CA-backed mode; pitfalls on authentication, HSTS, non-atomic swap,
  expiry and shipping transports. The skeleton ran against OpenSSL 3 and
  LibreSSL 3. By harvest.
- 2026-12-21: a missing pair points to the hand-over rule; `-text` is for display,
  a decision on a foreign certificate reads the DER. By harvest.
