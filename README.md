# Velvet Club

Браузерное казино на Rust и Leptos. Баланс виртуальных фишек безлимитный. Ставки определяют выплаты в истории раундов.

| Игра | Как играть |
| --- | --- |
| Слот-машина | До трёх вращений за серию. Очки всех выпавших символов суммируются. Ползунок задаёт вероятность выпадения трёх семёрок, а значения символов редактируются в настройках. |
| Колесо фортуны | Запишите от 2 до 24 секторов в текстовом поле справа, по одному на строку. Запись `Приз \| 2` добавляет к призу выплату в размере двух ставок. Повторяющиеся строки считаются отдельными секторами. |
| 21 очко | Сыграйте три раздачи с дилером. Победа по числу выигранных раздач даёт лёгкий вопрос, поражение — сложный, ничья — средний. При проигрыше матча проигрывается [анимация Tenor](https://tenor.com/view/%D0%BA%D0%B0%D0%B7%D0%B8%D0%BD%D0%BE-%D1%91%D0%B1%D0%B0%D0%BD%D1%8B%D0%B9%D1%80%D0%BE%D1%82-%D1%91%D0%B1%D0%B0%D0%BD%D1%8B%D0%B9%D1%80%D0%BE%D1%82%D1%8D%D1%82%D0%BE%D0%B3%D0%BE%D0%BA%D0%B0%D0%B7%D0%B8%D0%BD%D0%BE-%D1%82%D1%8B%D0%BA%D1%82%D0%BE%D1%82%D0%B0%D0%BA%D0%BE%D0%B9%D0%B1%D0%BB%D1%8F%D1%82%D1%8C-gif-21186799). |

Настройки, секторы колеса, история и прогресс серий сохраняются в `localStorage` для адреса сайта. Изменённые значения символов применяются к следующим вращениям.

## Запуск

Установите [Rust](https://rustup.rs/), добавьте цель WebAssembly и запустите Trunk.

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve --open
```

Сборка для статического хостинга:

```bash
trunk build --release --locked
```

Готовые файлы появятся в `dist/`. Вся игровая логика исполняется в браузере.

## GitHub Pages

Workflow `.github/workflows/deploy-pages.yml` собирает и публикует сайт при каждом пуше в `main`. Для этого в репозитории в разделе **Settings → Pages → Build and deployment → Source** должен быть выбран **GitHub Actions**. [Инструкция GitHub](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site#publishing-with-a-custom-github-actions-workflow)
