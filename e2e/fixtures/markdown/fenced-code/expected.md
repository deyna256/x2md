# Заметки по сборке

## Сборка

```sh
cargo build --release
```

## Проверка

~~~sh
cargo test --locked
~~~

## Пример Markdown внутри кода

````markdown
```rust
fn main() {
    println!("Привет");
}
```
````

## Отступный блок

    $ cargo run -- --help
    # комментарий в коде
    - это не список

## Код с разметкой

```text
# Не заголовок
- Не список
| Не таблица |
<script>alert(1)</script>
```

## Незакрытый забор

```json
{
  "name": "zametka",

  "version": "1.0.0"
}
