use std::io; // импортируем библиотеку

fn main() {
    loop {
        // 1. Запрашиваем первое число
        println!("Введите первое число:");
        let num1 = read_number();

        // 2. Запрашиваем оператор
        println!("Выберите действие (+, -, *, /):");
        let mut operator = String::new();
        io::stdin().read_line(&mut operator).unwrap();
        // Очищаем от пробелов и переносов строк, берем как ссылку на строку
        let operator = operator.trim();

        // 3. Запрашиваем второе число
        println!("Введите второе число:");
        let num2 = read_number();

        // 4. Выполняем вычисление с помощью match
        match operator {
            "+" => println!("Результат: {}", num1 + num2),
            "-" => println!("Результат: {}", num1 - num2),
            "*" => println!("Результат: {}", num1 * num2),
            "/" => {
                // Проверка деления на ноль
                if num2 == 0.0 {
                    println!("Ошибка: деление на ноль!");
                } else {
                    println!("Результат: {}", num1 / num2);
                }
            }
            _ => println!("Ошибка: неизвестное действие '{}'", operator),
        }
    }

    // Вспомогательная функция для безопасного чтения чисел (f64 для поддержки дробей)
    fn read_number() -> f64 {
        loop {
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            match input.trim().parse::<f64>() {
                Ok(num) => return num,
                Err(_) => println!("Некорректный ввод. Пожалуйста, введите число:"),
            }
        }
    }

}
