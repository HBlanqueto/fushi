#!/bin/sh
# populate.sh DIR: fills a throwaway Finder lab folder with sample items (scratchpad only).
set -e
d="$1"; mkdir -p "$d"; cd "$d"
mkdir -p "Fotos" "Documentos de prueba" "Carpeta vacía" "Proyectos 2026"
printf 'hola\n' > nota.txt
printf 'x\n' > "Informe trimestral de ventas 2026 versión final revisada.txt"
printf 'x\n' > "archivo-con-un-nombre-extremadamente-largo-sin-espacios-para-probar-truncado.txt"
printf '' > vacio.txt
printf '# Título\n' > README.md
textutil -convert rtf -output carta.rtf nota.txt
sips -s format png /System/Library/CoreServices/Finder.app/Contents/Resources/Finder.icns --out imagen.png >/dev/null
sips -s format jpeg imagen.png --out foto.jpg >/dev/null
mkfile -n 1500k datos.bin
mkfile -n 12m grande.dmg.bin
python3 -I - <<'PY'
import zlib
pdf=b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj 2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj 3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 300 200]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>endobj 4 0 obj<</Length 44>>stream\nBT /F1 24 Tf 40 90 Td (Hola Fushi) Tj ET\nendstream endobj 5 0 obj<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n"
open("documento.pdf","wb").write(pdf)
PY
zip -q comprimido.zip nota.txt
rm -rf Calculadora.app; mkdir -p Calculadora.app/Contents/MacOS
cat > Calculadora.app/Contents/Info.plist <<'PL'
<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleExecutable</key><string>calc</string><key>CFBundleIdentifier</key><string>org.fushi.lab.calc</string><key>CFBundleName</key><string>Calculadora</string><key>CFBundleShortVersionString</key><string>1.0</string></dict></plist>
PL
printf '#!/bin/sh\nexit 0\n' > Calculadora.app/Contents/MacOS/calc; chmod +x Calculadora.app/Contents/MacOS/calc
printf 'a\n' > "Fotos/viaje.txt"; printf 'b\n' > "Documentos de prueba/a.txt"
# dates for list/status formats: today, yesterday, 2 days ago, last year
touch nota.txt
touch -t $(date -v-1d +%Y%m%d)1530 README.md
touch -t $(date -v-2d +%Y%m%d)0905 carta.rtf
touch -t 202501151200 documento.pdf
touch -t 202312312359 datos.bin
