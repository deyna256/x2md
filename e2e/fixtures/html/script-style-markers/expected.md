# Release checklist

This page is a sample for the HTML end-to-end tests of the converter. It is the integration case of the set: one page that carries every element the tests look for, in English and in Russian, with headings, lists, links, code, a table and blocks of script and style that must not reach the result.

Эта страница — образец для сквозных проверок конвертера. Она собрана так, чтобы на одной странице были заголовки, списки, ссылки, код, таблица и блоки script и style, которых не должно быть в результате.

## Steps / Шаги

Every release follows the same four steps. The order matters, and the list below is the order in which they are done.

1.  Build the package — собрать пакет.
2.  Run the checks — запустить проверки.
3.  Tag the revision — пометить ревизию.
4.  Publish the notes — опубликовать заметки.

Если хотя бы один шаг пропущен, релиз откладывается. Порядок шагов не меняется от релиза к релизу.

## Before the build / Перед сборкой

*   The changelog is complete — список изменений заполнен.
*   The version number is bumped — номер версии увеличен.
*   The lock file is current — файл зависимостей актуален.
*   The licence text is present — текст лицензии на месте.
*   The examples still run — примеры запускаются.

### Details / Подробности

Each item of the list above has a short explanation in the guide. The guide is at [example.org/guide](https://example.org/guide), and the local copy is at [notes/latest.html](notes/latest.html).

Подробности по каждому пункту собраны в [разделе со списком](https://example.org/guide/checklist). Ссылка ведёт на зарезервированный домен, поэтому конвертер её не загружает.

## Commands / Команды

The build runs with `cargo build --release`, and the checks run with `cargo test --locked`. Both commands are printed by the checklist script.

```
steps = ["build", "check", "tag", "publish"]
for step in steps:
    print("running", step)
```

Команды запускаются в том же порядке, что и шаги списка. Если первая команда завершилась ошибкой, остальные не выполняются.

## Table / Таблица

| Step / Шаг | Command / Команда | Owner / Ответственный |
| - | - | - |
| Build / Сборка | `cargo build` | Team / Команда |
| Check / Проверка | `cargo test` | Team / Команда |
| Tag / Метка | `git tag v1.0.0` | Release / Релиз |
| Publish / Публикация | `git push --tags` | Release / Релиз |

В таблице четыре строки и три столбца. Заголовок таблицы двуязычный, как и остальные заголовки страницы.

## After the release / После релиза

After the release the notes are published and the checklist is archived. The archive keeps the state of the list at the moment the release was tagged.

*   Archive the checklist — сохранить список.
*   Announce the release — сообщить о релизе.
*   Open the next cycle — начать следующий цикл.

После релиза список не редактируется. Если в нём найдена неточность, исправление вносится в следующий цикл.

## Known limits / Известные ограничения

The checklist does not cover everything. The items below are known limits of the sample, and they are written here so that a reviewer does not have to look for them.

*   No images — изображений на странице нет.
*   No nested lists — вложенных списков нет.
*   No merged cells — объединённых ячеек нет.
*   No forms — форм на странице нет.

Известные ограничения — это не ошибки страницы, а её границы. Образец проверяет только то, что перечислено в первом абзаце, и всё остальное намеренно оставлено за пределами.

### Review / Проверка

Before the sample is used, the visible part is compared with the result by hand. Every marker that is written inside a script or a style element is searched for in the result, and the search has to come back empty.

Перед использованием образца видимая часть сравнивается с результатом вручную. Каждый маркер из блоков script и style ищется в результате, и поиск должен давать пусто.

## Archive / Архив

When a release cycle is finished, the checklist of that cycle is archived. The archive keeps the state of the list at the moment the release was tagged.

*   Copy the checklist — скопировать список.
*   Store the copy with the release — сохранить копию вместе с релизом.
*   Reset the counters — сбросить счётчики.
*   Start the next cycle — начать следующий цикл.

Архив хранится столько же, сколько и сам релиз. Список из архива не редактируется: он описывает состояние на момент публикации.
