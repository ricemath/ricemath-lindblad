# Worker notes demand-fd282eaef48b456b86cd5efbab47937b
- Plan: make ci.yml gate job run in ricemath-gate image by digest, fetch-depth 0, safe.directory step.
- Plan: trim gate-setup.sh to cargo fetch only; update gate-prerequisites.mjs tests; leave tools/gate.sh alone.
