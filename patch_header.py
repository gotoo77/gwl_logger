#!/usr/bin/env python3
import sys
from pathlib import Path

file = Path(sys.argv[1])
text = file.read_text(encoding="utf-8")

# Si le bloc n’existe pas déjà
if "extern \"C\"" not in text:
    text = text.replace(
        "#pragma once",
        "#pragma once\n\n#ifdef __cplusplus\nextern \"C\" {\n#endif\n"
    )
    text += "\n#ifdef __cplusplus\n}\n#endif\n"

file.write_text(text, encoding="utf-8")
print(f"✅ extern \"C\" ajouté dans {file}")
