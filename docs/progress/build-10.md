# 10 · First command from an empty folder

The binary now asks the existing CLI tree for root help under kelvin. The KiCad parser and its command paths stay unchanged. Kelvin help runs before project or server startup. AX accepts --json on either side of its verb and uses the AX error shape for bad arguments. Setup also supports JSON.

Reproduced with ~/kelvin-build/target-seat-mac/debug/kelvin (Dec 12 18:45) offline in an empty directory. Of 14 help calls only ax and root exited 0. Root identified kicad-cli. Plugin and eight AX verbs exited 2. MCP, API and render exited 1. No files appeared. In a StickHub copy, trailing JSON returned one U1, leading JSON exited 2, --refr returned plain text and inspect U999 correctly returned not_found with exit 1.

PC pending. Run blaze test -p kelvin-cli --test help and blaze test -p kelvin-ax ax::shell. For red, change tree().help("kelvin") to tree().help("kicad-cli") and force the JSON detection boolean false. Both integration cases must fail. Restore both lines and rerun. Also compare kelvin pcb --help and kelvin sch --help against the previous binary byte for byte. Local checks passed with git diff --check and rustfmt --edition 2024 --config skip_children=true --emit stdout on each changed Rust file. No local build.
