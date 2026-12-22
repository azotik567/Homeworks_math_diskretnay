#!/bin/bash

BIN="./target/debug/Homeworks"

# Пересобираем один раз перед запуском
cargo build --quiet || exit 1

pass=0
fail=0

run() {
    local name="$1"
    local input="$2"
    local expected="$3"

    local output
    output=$(printf "%b" "$input" | $BIN 2>&1)

    if echo "$output" | grep -qF "$expected"; then
        echo "OK   | $name"
        ((pass++))
    else
        echo "FAIL | $name"
        echo "     ожидалось: $expected"
        echo "     получено:  $output"
        ((fail++))
    fi
}

# ---------- comb ----------
run "comb(4,0)=1"              "0123\n2\n0 0\n"     "Ошибка: размер сочетания"
run "comb(4,4)=1"              "0123\n2\n4 0\n"     "0123"

# ---------- режим 1: сочетание -> номер ----------
run "rank 01 = 0"              "0123\n1\n01\n"     "Номер: 0"
run "rank 02 = 1"              "0123\n1\n02\n"     "Номер: 1"
run "rank 03 = 2"              "0123\n1\n03\n"     "Номер: 2"
run "rank 12 = 3"              "0123\n1\n12\n"     "Номер: 3"
run "rank 13 = 4"              "0123\n1\n13\n"     "Номер: 4"
run "rank 23 = 5"              "0123\n1\n23\n"     "Номер: 5"
run "rank 012 = 0"             "0123\n1\n012\n"    "Номер: 0"
run "rank 013 = 1"             "0123\n1\n013\n"    "Номер: 1"
run "rank 123 = 3"             "0123\n1\n123\n"    "Номер: 3"
run "rank 89 в 0-9 = 44"       "\n1\n89\n"         "Номер: 44"
run "rank ab в abc = 0"        "abc\n1\nab\n"      "Номер: 0"
run "rank ac в abc = 1"        "abc\n1\nac\n"      "Номер: 1"
run "rank bc в abc = 2"        "abc\n1\nbc\n"      "Номер: 2"
run "rank одиночный c = 2"     "abc\n1\nc\n"       "Номер: 2"

# ---------- режим 2: номер -> сочетание ----------
run "comb 2 0 = 01"            "0123\n2\n2 0\n"     "01"
run "comb 2 1 = 02"            "0123\n2\n2 1\n"     "02"
run "comb 2 2 = 03"            "0123\n2\n2 2\n"     "03"
run "comb 2 4 = 13"            "0123\n2\n2 4\n"     "13"
run "comb 2 5 = 23"            "0123\n2\n2 5\n"     "23"
run "comb 3 0 = 012"           "0123\n2\n3 0\n"     "012"
run "comb 4 0 = 0123"          "0123\n2\n4 0\n"     "0123"
run "comb 2 44 в 0-9 = 89"     "\n2\n2 44\n"       "89"
run "comb 2 0 в abc = ab"      "abc\n2\n2 0\n"     "ab"
run "comb 2 2 в abc = bc"      "abc\n2\n2 2\n"     "bc"
run "comb 1 2 в abc = c"       "abc\n2\n1 2\n"     "c"

# ---------- ошибки алфавита ----------
run "повтор в алфавите"        "0012\n1\n01\n"     "повторы"
run "недопустимый символ !"    "ab!\n1\nab\n"      "недопустимые символы"
run "пробел внутри алфавита"   "a b\n1\nab\n"      "недопустимые символы"

# ---------- ошибки режима ----------
run "режим 0"                  "abc\n0\nab\n"      "недопустимое число"
run "режим 3"                  "abc\n3\nab\n"      "недопустимое число"
run "режим не число"           "abc\nxyz\nab\n"    "не число"

# ---------- ошибки режима 1 ----------
run "символа нет в алфавите"   "abc\n1\nad\n"      "отсутствует"
run "повтор в сочетании"       "abc\n1\naa\n"      "повтор символа"
run "нарушен порядок (ca)"     "abc\n1\nca\n"      "нарушен порядок"
run "сочетание длиннее алфав." "abc\n1\nabcd\n"    "длиннее алфавита"

# ---------- ошибки режима 2 ----------
run "k = 0"                    "abc\n2\n0 0\n"     "размер сочетания"
run "k > n"                    "abc\n2\n5 0\n"     "размер сочетания"
run "номер вне диапазона"      "abc\n2\n2 3\n"     "номер должен быть"
run "номер не число"           "abc\n2\n2 abc\n"   "номер должен быть числом"
run "одно число вместо двух"   "abc\n2\n2\n"       "два числа"
run "три числа"                "abc\n2\n2 1 0\n"   "два числа"

echo
echo "Итого: $pass OK, $fail FAIL"
[ $fail -eq 0 ]