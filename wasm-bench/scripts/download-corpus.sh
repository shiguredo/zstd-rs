#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "$0")/.."

# 既定は公式ベンチマークと同じ 6 ファイルに絞り、--extended では
# Silesia の全 12 ファイルを切り詰めずに使う。
extended=false
if (( $# == 1 )) && [[ "$1" == --extended ]]; then
  extended=true
elif (( $# != 0 )); then
  echo "usage: $0 [--extended]" >&2
  exit 2
fi

silesia_url="https://sun.aei.polsl.pl/~sdeor/corpus/silesia.zip"
silesia_sha256="0626e25f45c0ffb5dc801f13b7c82a3b75743ba07e3a71835a41e3d9f63c77af"
corpus_dir="public/corpus"
eight_mib=8388608

if ${extended}; then
  names=(dickens xml ooffice nci mozilla samba mr osdb reymont sao webster x-ray)
else
  names=(dickens xml ooffice nci mozilla samba)
fi

tmp_dir="$(mktemp -d)"
trap 'rm -rf "${tmp_dir}"' EXIT

curl --fail --location --silent --show-error --retry 3 --retry-delay 5 \
  --output "${tmp_dir}/silesia.zip" "${silesia_url}"
echo "${silesia_sha256}  ${tmp_dir}/silesia.zip" | sha256sum --check -

unzip -q "${tmp_dir}/silesia.zip" "${names[@]}" -d "${tmp_dir}"

rm -rf "${corpus_dir}"
mkdir -p "${corpus_dir}"

if ${extended}; then
  for name in "${names[@]}"; do
    cp "${tmp_dir}/${name}" "${corpus_dir}/${name}"
  done
else
  cp "${tmp_dir}/dickens" "${corpus_dir}/dickens"
  cp "${tmp_dir}/xml" "${corpus_dir}/xml"
  cp "${tmp_dir}/ooffice" "${corpus_dir}/ooffice"
  head -c "${eight_mib}" "${tmp_dir}/nci" > "${corpus_dir}/nci"
  head -c "${eight_mib}" "${tmp_dir}/mozilla" > "${corpus_dir}/mozilla"
  head -c "${eight_mib}" "${tmp_dir}/samba" > "${corpus_dir}/samba"
fi

declare -A expected_sizes
if ${extended}; then
  expected_sizes=(
    [dickens]=10192446
    [xml]=5345280
    [ooffice]=6152192
    [nci]=33553445
    [mozilla]=51220480
    [samba]=21606400
    [mr]=9970564
    [osdb]=10085684
    [reymont]=6627202
    [sao]=7251944
    [webster]=41458703
    [x-ray]=8474240
  )
else
  expected_sizes=(
    [dickens]=10192446
    [xml]=5345280
    [ooffice]=6152192
    [nci]=${eight_mib}
    [mozilla]=${eight_mib}
    [samba]=${eight_mib}
  )
fi

for name in "${names[@]}"; do
  actual_size="$(stat -c %s "${corpus_dir}/${name}")"
  if [ "${actual_size}" != "${expected_sizes[${name}]}" ]; then
    echo "unexpected corpus size for ${name}: expected ${expected_sizes[${name}]}, got ${actual_size}" >&2
    exit 1
  fi
done

# 計測側はこのマニフェストを読んでコーパスを読み込む。
{
  printf '['
  separator=""
  for name in "${names[@]}"; do
    printf '%s"%s"' "${separator}" "${name}"
    separator=","
  done
  printf ']\n'
} > "${corpus_dir}/files.json"

if ${extended}; then
  echo "extended corpus (12 files) is ready at ${corpus_dir}"
else
  echo "corpus (6 files) is ready at ${corpus_dir}"
fi
