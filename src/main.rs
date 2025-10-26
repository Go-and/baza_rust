fn main() {
    // Переменные и неизменяемость
    let x = 5;
    println!("Значение x: {}", x);
    
    // Для изменяемой переменной используем mut
    let mut y = 10;
    println!("Изначальное значение y: {}", y);
    y = 15;
    println!("Новое значение y: {}", y);
    
    // Типы данных
    let integer: i32 = 42;
    let float: f64 = 3.14;
    let boolean: bool = true;
    let character: char = 'R';
    
    println!("Целое число: {}", integer);
    println!("Дробное число: {}", float);
    println!("Булево значение: {}", boolean);
    println!("Символ: {}", character);
    
    // Функции
    let result = add_numbers(5, 3);
    println!("Результат сложения: {}", result);
    
    // Условные операторы
    let number = 7;
    if number < 5 {
        println!("Число меньше 5");
    } else {
        println!("Число больше или равно 5");
    }
    
    // Циклы
    println!("Счет от 1 до 3:");
    for i in 1..4 {
        println!("{}", i);
    }
    
    // Векторы (аналоги массивов)
    let numbers = vec![1, 2, 3, 4, 5];
    println!("Вектор: {:?}", numbers);
    
    // Строки
    let greeting = String::from("Привет, Rust!");
    println!("{}", greeting);
}

fn add_numbers(a: i32, b: i32) -> i32 {
    a + b  // Возвращаемое значение (без точки с запятой)
}
