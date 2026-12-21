# D2W — D2K для Windows

**D2W — неофициальная настольная реализация D2K для Windows 11 x64.** Приложение анализирует соединения на компьютере, подбирает параметры обработки трафика и запоминает удачные варианты. Устанавливать D2K на роутер не требуется.

В панели можно следить за активными поисками, просматривать каталог стратегий и проверять последние подключения. При первом запуске открывается светлая тема в стиле D2K. Переключатель тёмной темы находится в верхней панели.

## Сборка

Нужны Windows 11 x64, Rust stable MSVC, Visual Studio Build Tools с C++, Windows SDK с SignTool, Python 3, PowerShell 7 и NSIS 3. Если NSIS отсутствует, скрипт попытается установить его через Chocolatey. Запустите в корне проекта в PowerShell 7.

```powershell
cargo test --locked --release --target x86_64-pc-windows-msvc -p d2w-engine -p d2w-desktop
./packaging/build.ps1
```

Скрипт загружает WinDivert и проверяет контрольные суммы и подпись драйвера.

- Переносная версия — `build/portable/D2W.exe`. Сохраняйте папку `D2W.data` рядом с приложением.
- Установщик — `dist/D2W-Desktop-x64.exe`.

Для работы драйвера нужны права администратора. Перед запуском остановите другие программы, которые обрабатывают тот же трафик через WinDivert. Подписанный канал D2W пока не настроен. Проверяйте [выпуски](https://github.com/YOZH3G/d2w/releases) вручную.

## Лицензия

D2W распространяется по [AGPL-3.0-only](LICENSE). [Палитра D2K](https://github.com/necronicle/d2k/blob/f0c91ff3c7e4d6b9d624148a6b7fc13db23116b8/internal/web/assets/panel.css) © 2026 Necronicle, MIT. Сведения об исходном коде, авторах и лицензиях компонентов собраны в [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
