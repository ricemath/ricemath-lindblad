step "user pages do not claim packages are absent from registries (standard-library check)"
python3 -I tools/check_install_texts.py --self-test
python3 -I tools/check_install_texts.py
