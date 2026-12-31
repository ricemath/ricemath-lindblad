# Exact libm version, baseline bits, API inventory, numeric edges and seeded laws.
step "Plain API pins, edge inputs and properties"
python3 -I tools/parts.py --write
cargo test --offline --locked -j 2 --test plain_api --test edge_inputs --test properties --test api_names --test validation_report_coverage
