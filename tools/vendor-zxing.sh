#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright © 2026 Aurélien Pierre
#
# ZXing-C++, the barcode and QR code reader (docs/supplies.md, "Codes"), kept
# in the repository at a pinned release: its readers alone, no writer, no
# Aztec, MaxiCode or PDF417 (third_party/zxing-cpp/). crates/sioul-app/build.rs
# compiles the files listed there with the C++ compiler that builds the
# window's own C++, on every system and on Android, so that no CMake and no
# package of the system is needed. Apache-2.0, which GPL-3.0 projects may include.
#
#     tools/vendor-zxing.sh v3.2.1
#
# Replaces third_party/zxing-cpp/ with that release's files; read the diff,
# then change ZXING_VERSION in build.rs if the list of files changed.
set -euo pipefail
tag=${1:?a release tag, such as v3.2.1}
here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git clone -q --depth 1 --branch "$tag" https://github.com/zxing-cpp/zxing-cpp.git "$work/src"
from=$work/src/core/src
to=$here/third_party/zxing-cpp
rm -rf "$to"
mkdir -p "$to/src"
cp "$work/src/LICENSE" "$to/LICENSE-zxing-cpp"
# libzueci says its licence by its SPDX name alone: its text written after ZXing's.
cat >> "$to/LICENSE-zxing-cpp" << 'BSD'

--------------------------------------------------------------------------------
libzueci (src/libzueci/), carried by ZXing-C++: SPDX-License-Identifier BSD-3-Clause

Copyright (C) 2022 gitlost

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.
3. Neither the name of the copyright holder nor the names of its contributors
   may be used to endorse or promote products derived from this software
   without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
BSD
# Every header of the parts kept; the sources the readers need (core/CMakeLists.txt, ZXING_READERS on, ZXING_WRITERS off).
for dir in . oned datamatrix qrcode libzueci librscpp; do
    mkdir -p "$to/src/$dir"
    cp "$from/$dir"/*.h "$to/src/$dir/"
done
cp "$from/libzueci/zueci.c" "$to/src/libzueci/"
cp "$from/libzueci/README.md" "$to/src/libzueci/" 2>/dev/null || true
for f in Barcode BarcodeFormat BitMatrix BitMatrixIO CharacterSet CreateBarcode Content ECI Error GTIN JSON ReadBarcode ReedSolomon Utf WriteBarcode ZXingCpp BitArray HRI BinaryBitmap BitSource ConcentricFinder GlobalHistogramBinarizer GridSampler LocalGrid HybridBinarizer MultiFormatReader PerspectiveTransform ResultPoint TextDecoder WhiteRectDetector; do
    cp "$from/$f.cpp" "$to/src/"
done
for f in ODUPCEANCommon ODCodabarReader ODCode39Reader ODCode93Reader ODCode128Reader ODDataBarCommon ODDataBarReader ODDataBarExpandedBitDecoder ODDataBarExpandedReader ODDataBarLimitedReader ODDXFilmEdgeReader ODITFReader ODTelepenReader ODMultiUPCEANReader ODReader; do
    cp "$from/oned/$f.cpp" "$to/src/oned/"
done
for f in DMBitLayout DMVersion DMDataBlock DMDecoder DMDetector DMReader; do
    cp "$from/datamatrix/$f.cpp" "$to/src/datamatrix/"
done
for f in QRCodecMode QRErrorCorrectionLevel QRVersion QRBitMatrixParser QRDataBlock QRDecoder QRDetector QRFormatInformation QRReader; do
    cp "$from/qrcode/$f.cpp" "$to/src/qrcode/"
done
# The header CMake makes from core/Version.h.in, for these choices.
version=${tag#v}
IFS=. read -r major minor patch <<< "$version"
cat > "$to/src/Version.h" << VERSION
// Made by tools/vendor-zxing.sh from core/Version.h.in of ZXing-C++ $tag:
// readers on, writers off; 1D, Data Matrix and QR codes; Unicode.
// SPDX-License-Identifier: Apache-2.0

#pragma once

#define ZXING_READERS

#define ZXING_ENABLE_1D 1
#define ZXING_ENABLE_AZTEC 0
#define ZXING_ENABLE_DATAMATRIX 1
#define ZXING_ENABLE_MAXICODE 0
#define ZXING_ENABLE_PDF417 0
#define ZXING_ENABLE_QRCODE 1
#define ZXING_ENABLE_UNICODE 1

#define ZXING_VERSION_MAJOR $major
#define ZXING_VERSION_MINOR $minor
#define ZXING_VERSION_PATCH $patch
#define ZXING_VERSION_SUFFIX ""

#define ZXING_VERSION_STR "$version"
VERSION
cat > "$to/README.md" << README
# ZXing-C++ $tag, readers only

From https://github.com/zxing-cpp/zxing-cpp at tag \`$tag\` ($(git -C "$work/src" rev-parse HEAD)), Apache-2.0 (\`LICENSE-zxing-cpp\`).
Copied by \`tools/vendor-zxing.sh $tag\`: the readers' files of \`core/src\` (no writer; no Aztec, MaxiCode or PDF417), and \`src/Version.h\` made from \`core/Version.h.in\`. Not changed otherwise.
Compiled by \`crates/sioul-app/build.rs\` with the window's own C++ (docs/supplies.md, "Codes").
README
echo "third_party/zxing-cpp: $(find "$to" -type f | wc -l) files, $(du -sh "$to" | cut -f1)"
