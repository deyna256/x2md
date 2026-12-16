# Ячейки таблицы со ссылками и кодом

Эта страница — образец для сквозных проверок конвертера. Она проверяет, что ячейки таблицы, в которых лежат ссылки и встроенный код, сохраняют и подпись ссылки, и адрес, и оформление кода.

Таблицы ниже описывают вымышленный набор инструментов для работы с документами. Адреса ведут на зарезервированный домен, названия команд придуманы для примера, персональных данных на странице нет.

## Команды и справка

Первая таблица связывает задачу, страницу справки и команду. В каждой строке ровно три ячейки, и ни одна из них не пустая.

| Задача | Справка | Команда |
| - | - | - |
| Состояние рабочего дерева | [описание](https://example.org/docs/status) | `git status` |
| История коммитов | [описание](https://example.org/docs/log) | `git log --oneline` |
| Разница между ревизиями | [описание](https://example.org/docs/diff) | `git diff` |
| Создание ветки | [описание](https://example.org/docs/branch) | `git branch feature` |
| Переход на ветку | [описание](https://example.org/docs/switch) | `git switch feature` |
| Сборка проекта | [описание](https://example.org/docs/build) | `cargo build` |
| Сборка с оптимизацией | [описание](https://example.org/docs/release) | `cargo build --release` |
| Запуск проверок | [описание](https://example.org/docs/test) | `cargo test --locked` |
| Форматирование кода | [описание](https://example.org/docs/fmt) | `cargo fmt` |
| Статический анализ | [описание](https://example.org/docs/clippy) | `cargo clippy` |
| Список файлов | [описание](https://example.org/docs/list) | `ls -la` |
| Подсчёт строк | [описание](https://example.org/docs/count) | `wc -l input.html` |

Ссылка в средней ячейке ведёт на страницу справки, а команда в правой ячейке записана как код. В результате обе ячейки сохраняют своё содержимое, а строка таблицы остаётся одной строкой.

## Файлы проекта

Вторая таблица описывает файлы проекта. В первой ячейке стоит имя файла, во второй — ссылка на пример, в третьей — команда, которая этот файл открывает.

| Файл | Пример | Команда |
| - | - | - |
| input.html | [пример](https://example.org/examples/input) | `cat input.html` |
| expected.md | [пример](https://example.org/examples/expected) | `cat expected.md` |
| README.md | [пример](https://example.org/examples/readme) | `cat README.md` |
| config.toml | [пример](https://example.org/examples/config) | `nano config.toml` |
| notes.txt | [пример](https://example.org/examples/notes) | `less notes.txt` |
| report.md | [пример](https://example.org/examples/report) | `less report.md` |
| archive.tar.gz | [пример](https://example.org/examples/archive) | `tar -tzf archive.tar.gz` |
| backup | [пример](https://example.org/examples/backup) | `du -sh backup` |

Имена файлов в первой ячейке записаны обычным текстом, а не кодом. Так сделано намеренно: образец проверяет, что ячейка с кодом и ячейка с обычным текстом выглядят в результате по-разному.

## Что должен показать результат

В результате у каждой таблицы есть строка заголовка, строка разделителя и строки данных. Содержимое ячеек не меняется: ссылка остаётся ссылкой, код остаётся кодом, обычный текст остаётся обычным текстом.

Порядок строк и порядок ячеек в строке сохраняются. Таблица остаётся компактной: конвертер не дополняет ячейки пробелами до самой длинной.

Адреса ссылок в ячейках не загружаются и не изменяются. Они записаны в исходной странице и попадают в результат в том же виде.

## Параметры и справка

Третья таблица связывает параметр, страницу справки и пример значения. В каждой строке три ячейки.

| Параметр | Справка | Пример |
| - | - | - |
| Входной каталог | [описание](https://example.org/docs/option-input) | `./src` |
| Выходной каталог | [описание](https://example.org/docs/option-output) | `./out` |
| Временный каталог | [описание](https://example.org/docs/option-temp) | `./tmp` |
| Файл журнала | [описание](https://example.org/docs/option-log) | `./work.log` |
| Уровень журнала | [описание](https://example.org/docs/option-level) | `info` |
| Кодировка | [описание](https://example.org/docs/option-encoding) | `utf-8` |
| Формат результата | [описание](https://example.org/docs/option-format) | `markdown` |
| Перезапись файлов | [описание](https://example.org/docs/option-overwrite) | `no` |
| Число повторов | [описание](https://example.org/docs/option-retries) | `2` |
| Тайм-аут | [описание](https://example.org/docs/option-timeout) | `30s` |
| Параллельные задачи | [описание](https://example.org/docs/option-jobs) | `4` |
| Пропуск скрытых файлов | [описание](https://example.org/docs/option-hidden) | `yes` |

Четвёртая таблица описывает проверки, которые выполняются после конвертации. В первой ячейке — название проверки, во второй — ссылка на её описание, в третьей — команда запуска.

| Проверка | Описание | Команда |
| - | - | - |
| Наличие результата | [описание](https://example.org/checks/output) | `ls -l out` |
| Кодировка результата | [описание](https://example.org/checks/encoding) | `file out/result.md` |
| Пустые строки | [описание](https://example.org/checks/blank-lines) | `grep -c "^$" out/result.md` |
| Заголовки | [описание](https://example.org/checks/headings) | `grep -c "^#" out/result.md` |
| Списки | [описание](https://example.org/checks/lists) | `grep -c "^\\*" out/result.md` |
| Таблицы | [описание](https://example.org/checks/tables) | `grep -c "^\|" out/result.md` |
| Ссылки | [описание](https://example.org/checks/links) | `grep -c "](" out/result.md` |
| Блоки кода | [описание](https://example.org/checks/code) | `grep -c fence out/result.md` |
| Конец файла | [описание](https://example.org/checks/tail) | `tail -c 1 out/result.md` |
| Размер результата | [описание](https://example.org/checks/size) | `du -h out/result.md` |

В четвёртой таблице в ячейках с кодом встречаются символы, которые в обычном тексте пришлось бы экранировать. Внутри кода они остаются без изменений, и это ещё одна причина держать команды в отдельной ячейке.

## Форматы и команды

Пятая таблица связывает формат файла, страницу с его описанием и команду, которая этот формат читает.

| Формат | Описание | Команда |
| - | - | - |
| Текст | [описание](https://example.org/formats/text) | `cat file.txt` |
| Markdown | [описание](https://example.org/formats/markdown) | `cat file.md` |
| HTML | [описание](https://example.org/formats/html) | `cat file.html` |
| CSV | [описание](https://example.org/formats/csv) | `column -t -s, file.csv` |
| TSV | [описание](https://example.org/formats/tsv) | `column -t -s"\t" file.tsv` |
| Архив | [описание](https://example.org/formats/archive) | `tar -tzf file.tar.gz` |
| Журнал | [описание](https://example.org/formats/log) | `tail -n 50 file.log` |
| Конфигурация | [описание](https://example.org/formats/config) | `nano config.toml` |
| Сценарий | [описание](https://example.org/formats/script) | `sh run.sh` |
| Резервная копия | [описание](https://example.org/formats/backup) | `cp -r backup restore` |

В пятой таблице в ячейках с кодом встречаются кавычки и обратные слэши. Внутри кода они остаются без изменений, поэтому команда остаётся готовой к копированию.

## Журнал и его команды

Шестая таблица связывает запись журнала, страницу с описанием и команду, которая эту запись показывает.

| Запись | Описание | Команда |
| - | - | - |
| Начало сборки | [описание](https://example.org/log/start) | `grep "start" work.log` |
| Конец сборки | [описание](https://example.org/log/end) | `grep "end" work.log` |
| Предупреждение | [описание](https://example.org/log/warning) | `grep "warn" work.log` |
| Ошибка | [описание](https://example.org/log/error) | `grep "error" work.log` |
| Резервная копия | [описание](https://example.org/log/backup) | `grep "backup" work.log` |
| Очистка | [описание](https://example.org/log/clean) | `grep "clean" work.log` |
| Публикация | [описание](https://example.org/log/publish) | `grep "publish" work.log` |
| Откат | [описание](https://example.org/log/rollback) | `grep "rollback" work.log` |

Шестая таблица закрывает страницу. В ней, как и в остальных, ссылка и код стоят в разных ячейках.
