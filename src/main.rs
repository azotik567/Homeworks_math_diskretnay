use std::{
    collections::HashSet,
    io::{self},
};

fn comb(n: u64, mut k: u64) -> u64 {
    if k > n {
        return 0;
    }
    if k > n - k {
        k = n - k;
    }
    let mut res: u64 = 1;

    for i in 1..=k {
        res = res * (n - i + 1) / i;
    }
    res
}
fn do_task(mode: i32, alphabet: &str) {
    let n: u64 = alphabet.len() as u64;
    let bytes: &[u8] = alphabet.as_bytes();

    if mode == 1 {
        println!("Пожалуйста введите строку сочетание");
        let mut comb_str = String::new();
        io::stdin()
            .read_line(&mut comb_str)
            .expect("Не удалось прочитать строку-сочетание");
        let comb_str = comb_str.trim();

        let k = comb_str.len() as u64;
        if k > n {
            println!("Ошибка: сочетание длиннее алфавита");
            return;
        }
        let comb_bytes: &[u8] = comb_str.as_bytes();
        for i in 0..k as usize {
            if !bytes.contains(&comb_bytes[i]) {
                println!(
                    "Ошибка: символ '{}' отсутствует в алфавите",
                    comb_bytes[i] as char
                );
                return;
            }
            for j in 0..i as usize {
                if comb_bytes[i] == comb_bytes[j] {
                    println!("Ошибка: повтор символа '{}'", comb_bytes[i] as char);
                    return;
                }
            }
        }
        let mut rank: u64 = 0;
        let mut j: u64 = 0;
        for i in 0..k {
            while j < n && bytes[j as usize] != comb_bytes[i as usize] {
                rank += comb(n - j - 1, k - i - 1);
                j += 1;
            }
            if j == n {
                println!("Ошибка: нарушен порядок символов сочетаний");
                return;
            }
            j += 1;
        }
        println!("Номер: {}", rank);
        return;
    } else {
        println!("Введите размер сочетания и номер через пробел:");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Не удалось прочитать данные");
        let parts: Vec<&str> = input.split_whitespace().collect();

        if parts.len() != 2 {
            println!("Ошибка: необходимо ввести два числа");
            return;
        }

        let k: u64 = match parts[0].parse() {
            Ok(v) => v,
            Err(_) => {
                println!("Ошибка: размер сочетания должен быть числом");
                return;
            }
        };
        let mut rank: u64 = match parts[1].parse() {
            Ok(v) => v,
            Err(_) => {
                println!("Ошибка: номер должен быть числом");
                return;
            }
        };

        if k < 1 || k > n {
            println!("Ошибка: размер сочетания должен быть от 1 до {}", n);
            return;
        }

        let total = comb(n, k);
        if rank >= total {
            println!("Ошибка: номер должен быть от 0 до {}", total - 1);
            return;
        }

        let mut j: u64 = 0;
        for i in 0..k {
            while rank >= comb(n - j - 1, k - i - 1) {
                rank -= comb(n - j - 1, k - i - 1);
                j += 1;
            }
            print!("{}", bytes[j as usize] as char);
            j += 1;
        }
        println!();
    }
    return;
}
fn main() {
    let mut user_alph: String = String::new();
    println!("Введите пользовательский алфавит или пробел для алфавита 0-9");
    io::stdin()
        .read_line(&mut user_alph)
        .expect("Не удалось прочитать алфавит");
    user_alph = user_alph.trim().to_string();
    if user_alph.is_empty() {
        user_alph = "0123456789".to_string();
    }
    if !(user_alph.chars().all(|c: char| c.is_ascii_alphanumeric())) {
        println!("в состав алфавита входят недопустимые символы");
        return;
    }
    if user_alph.len() != user_alph.chars().collect::<HashSet<_>>().len() {
        println!("В алфавите присутствуют повторы");
        return;
    }
    println!(
        "Выберите режим 1 или 2 (1 - поиск по номеру сочетание, 2 - по сочетанию определить номер"
    );
    let mut user_choice: String = String::new();
    io::stdin()
        .read_line(&mut user_choice)
        .expect("Не удалось прочитать режим работы");
    let mode: i32 = user_choice
        .trim()
        .parse::<i32>()
        .expect("Введено не число для режима");
    if !((mode == 1) || (mode == 2)) {
        println!("Введено недопустимое число для режима");
        return;
    }
    do_task(mode, &user_alph);
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_comb() {
        assert_eq!(comb(4, 2), 6);
        assert_eq!(comb(5, 2), 10);
        assert_eq!(comb(4, 0), 1);
        assert_eq!(comb(2, 5), 0);
    }
}
