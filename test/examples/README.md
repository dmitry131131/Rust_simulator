# Примеры ToyMachine

Из корня репозитория запусти любой готовый файл `.toy`:

```bash
cargo run -- test/examples/load_store.toy
cargo run -- test/examples/execute_data.toy
echo $?
```

Первая команда должна вывести `r1 = 4660` и `r2 = 4660` и завершиться с кодом `0`. Вторая должна сообщить об ошибке выборки с `access: Execute` и завершиться с ненулевым кодом.

## Корректные программы

| Файл | Что проверяет | Ожидаемый результат |
|---|---|---|
| `arithmetic.toy` | Переполнение, знаковое и беззнаковое деление, остаток | `r2 = 0`, `r3 = 65529`, `r4 = 65533`, `r5 = 32764`, `r6 = 1` |
| `call_return.toy` | Переход к подпрограмме, запись адреса возврата, возврат | `r1 = 42`, `r15 = 8` |
| `load_store.toy` | Чтение из CDATA, запись в DATA и чтение записанного | `r1 = r2 = 4660` |
| `execute_smc.toy` | Запись команды в SMC и её исполнение | Штатная остановка с `pc = 0x80` |

## Ошибки

| Файл | Что проверяет | Ожидаемая причина |
|---|---|---|
| `bad_magic.toy` | Неверная сигнатура | `InvalidSignature` |
| `short_header.toy` | Обрезанный заголовок | `TruncatedFile` |
| `truncated_code.toy` | В секции кода отсутствует последний байт | `TruncatedFile` |
| `bad_code_size.toy` | Размер кода не кратен четырём | `InvalidCodeSize` |
| `overlapping_sections.toy` | Код пересекает начало CDATA | `SectionOverflow` |
| `bad_section_order.toy` | DATA начинается раньше CDATA | `InvalidSectionOrder` |
| `reserved_opcode.toy` | Зарезервированный opcode `0xF` | `Decode / InvalidInstruction` |
| `invalid_cmp.toy` | Зарезервированный предикат `CMP 0xC` | `Decode / InvalidInstruction` |
| `write_code.toy` | Запись в CODE по адресу `0x0004` | `DataAccess / AccessDenied / Write` |
| `write_cdata.toy` | Запись в CDATA по адресу `0x0080` | `DataAccess / AccessDenied / Write` |
| `read_protected.toy` | Чтение по защищённому адресу `0x0002` | `DataAccess / AccessDenied / Read` |
| `execute_data.toy` | Выборка инструкции из DATA по адресу `0x0100` | `Fetch / AccessDenied / Execute` |

В текущем `main` ошибки загрузки возвращаются с кодом `1`. При ошибке исполнения `.expect()` печатает причину в сообщении о панике. Для обычной debug-сборки эти примеры завершаются с кодом `101`.

## Пересборка примеров

```bash
python3 test/examples/build_examples.py
```

Скрипт использует `test/assemble_toymachine.py` из репозитория. Он добавляет разметку CDATA, DATA и SMC к примерам, которым она нужна, и генерирует некорректные двоичные файлы для проверок загрузчика и декодера.
