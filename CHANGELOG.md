# Changelog

Each release's section below becomes its GitHub release notes
(`scripts/release-notes.py`); the release fails without one.

## 3.7.7

### Fixes

- A flash refused before writing anything (a custom ROM whose super layout
  cannot be built, a missing super size, an excluded patched image and so
  on) now shows the refusal itself in the GUI and CLI. It used to be
  reported as "Flash aborted by user".
- Partitions skipped after a failed write no longer make a completed
  install look failed: the GUI reports the rest as installed and lists
  what was skipped. A failed attempt that was retried is dropped from the
  results too.
- Custom ROM installs no longer stop with "could not read the size of
  super" when `getvar partition-size:super` is refused. The partition name
  is read from `super-partition-name` and `getvar all` is checked first.
- Missing logical partitions such as `my_company` and `my_preload` are
  created with the other slot's size when it has them, otherwise with 0
  and then 4096 if creation fails. Creating them with 0 on OPlus fastbootd
  made the following write fail with `No such file or directory`.
- Root patching accepts GKI kernels whose release string carries `-gki`
  instead of `androidNN` (for example LineageOS `5.10.276-gki-…`).
- SukiSU Ultra is now SukiSU Nova: its name and repository are updated.

## 3.7.6

### Fixes

- On Linux, installing `payload_dumper` or system packages through
  `pkexec` now passes an absolute path from the root-owned system
  directories (`/usr/bin`, `/bin`, `/usr/sbin`, `/sbin`). Before, `pkexec`
  refused the relative name and the install fell back to `~/.local/bin`;
  the caller's `PATH` is never consulted.
- `lfff flash-partition boot_a --firmware-dir …` finds `boot.img`: image
  names are matched without their `_a`/`_b` suffix.
- Official firmware search retries a failed certificate request three
  times, so one timeout no longer drops that server for the whole search.
- `install.sh` accepts `--version vX.Y.Z` as the usage shows, as well as
  `--version=vX.Y.Z`.
- Copying and moving extracted images refuse symlinks at the source and
  destination, including dangling ones.
- A long non-ASCII link no longer crashes the downloader while formatting
  the error message.

## 3.7.5

### Fixes

- The install and OTA repair wait for fastbootd to answer fastboot
  commands before using it. A fastbootd port that appears in
  `fastboot devices` before it starts responding no longer makes the
  first install fail; the phone is waited for until
  `getvar is-userspace` answers (#23).
- Repair updates (OTA) now names the versions it is for: phones flashed
  by LibreFastbootFirmwareFlasher before 3.5.0, or with super rebuild
  turned off.

### Interface

- Switch slot A/B says it works in fastbootd (recommended) as well as
  bootloader fastboot, and offers Reboot to fastbootd when the phone is
  booted in Android. The CLI error now suggests
  `lfff reboot fastbootd`.

## 3.7.4

### Fixes

- The connection test goes from Android straight to fastbootd instead of
  bootloader fastboot first. Phones that cannot stay in the bootloader
  (OnePlus Ace 5 on ColorOS 17) no longer fail it after 60 seconds, and
  fastbootd listed as plain `fastboot` with `is-userspace: yes` is accepted
  (#22).

### Builds

- Rust 1.100+, zip 9, lz4_flex 0.14, rsa 0.10, rand 0.10, sha1/sha2 0.11,
  base64 0.23, aes 0.9, ctr 0.10, zbus 6, rfd 0.18, arboard 3.7 and the
  rest of the dependencies updated to their latest versions.

## 3.7.3

### Interface

- The firmware confirmation dialog fits smaller windows. Details scroll
  separately from the warning and action buttons. The dialog keeps keyboard
  focus inside, supports keyboard selection of the modem route, and returns
  focus to the install button when dismissed.
- At narrow window widths, navigation uses a compact rail, tools use one
  column, and the settings controls fit without clipping.
- Navigation, tool pins, segmented controls, and colour choices support
  keyboard activation with visible focus. The warning shown during flashing
  is easier to read in the light theme.
- Theme, colour, language, and scale changes no longer wait for a full-window
  animation. The version card on the home page uses only the space it needs.

### Fixes

- Opening links and the log folder also works on BSD.

## 3.7.2

### Builds

- FreeBSD and OpenBSD: the CLI and the GUI are built in FreeBSD 15 and
  OpenBSD 8.0 VMs and published as `lfff-{,-gui-}{freebsd,openbsd}-x86_64.tar.gz`;
  the installer recognises both systems. The GUI uses Slint's software renderer
  there, because `skia-safe` has no BSD target, and finds system fonts through
  a vendored fontique carrying linebender/parley#977 — without it, fontique
  enumerates fonts on Linux and FreeBSD only and the GUI would draw no text.
- Slint 1.19.1 (was 1.18.1), with the vendored Material 3 components refreshed
  from the same tag.

## 3.7.1

### Fixes

- The camera works again after coming back from a custom ROM: `my_company`
  and `my_preload` are written even when the ROM's super rebuild deleted
  them (#21). The stock `/vendor/etc/fstab.qcom` mounts `overlay` over
  `/product/{app,priv-app,lib,lib64}` with `/my_preload` among the lower
  dirs; without it the mounts fail, `/product/lib64` never sees the OPlus
  libraries in `/my_product/lib64`, and the camera cannot load
  `libCombineLutJni.so`. Before, the stand-ins were written only where the
  phone already listed the partitions, which is exactly what a ROM's
  rebuild removes. OxygenOS/ColorOS/realme UI firmware is recognised by its
  `my_*` partitions.
- The stand-ins also go into the other slot (about 700 KB together): the
  next system update switches to that slot and its payload does not carry
  them, so leaving it without `my_preload` would bring the same camera
  failure back after the update.

### Interface

- The install's "Don't install" list is always visible, and ticking a
  partition no longer needs root: the partition is simply left alone. When
  the install switches slots, copying the current images there — the safe
  way — is its own checkbox, marked as needing root for Shell; without it,
  the target slot keeps its old copies, and the log says so before anything
  is written. Before, ticking a partition with no root stopped the install
  after the phone had already left Android. Dynamic partitions still cannot
  be skipped when slots switch.

## 3.7.0

### Root

- Root with KernelSU, KernelSU Next or SukiSU Ultra, from the fork's latest
  release: a "Root" checkbox on the install's last step (`lfff flash --root`)
  and a Root tool (`lfff root`) for the build the phone already runs. The
  firmware's init_boot (or boot) is patched with the fork's own ksud and
  flashed instead of the stock one; the kernel version is read from the
  firmware's boot.img, and a non-GKI kernel is refused before anything is
  flashed. Everything is patched on the computer: SukiSU Ultra, which has
  no desktop ksud, is patched by KernelSU's with SukiSU's own module and
  init. The manager app can be installed once the phone has started.

### Flashing

- Custom ROMs, at your own risk: a "Custom ROM" checkbox on the install's
  last step (`lfff flash --custom-rom` in the terminal) wipes super and
  rebuilds it from the ROM's own partition layout, whatever the phone had.
  Both slots lose everything in super, and partitions the ROM does not
  carry are deleted. It needs the ROM unpacked from its .zip with
  payload.bin, and refuses before flashing anything if the layout cannot
  be built or does not match the ROM's images. Snapdragon and MediaTek.

### Fixes

- `my_company` and `my_preload`, which some firmware leaves out, get their
  empty factory images on every Snapdragon route, Android 16 included, and
  whatever they held before: after a custom ROM or another build they kept
  old contents and the camera did not work (#20). A slot that lacks one the
  other slot has gets it created.
- Cancelling a firmware download deletes what was downloaded so far.
  Closing the app or losing the connection still keeps it, and the next
  download of the same firmware continues it.

### Logs

- Every session's log is saved to disk, in `~/.local/state/lfff/logs/`
  (the newest 30): the app's whole run, and each `lfff flash`, `root`,
  `flash-partition` and `set-slot` with the command, the answers given
  and the exit code. "Logs of past sessions" in About opens the folder;
  attach the log to a bug report.

## 3.6.0

### Flashing

- The Snapdragon method follows the firmware's Android version. Up to
  Android 16 the modem goes through the bootloader again, as before 3.4.0.
  Android 17 is flashed entirely in fastbootd with a slot switch: flashing
  ColorOS 17 through the bootloader can brick the phone, so that route is
  refused there even when chosen on purpose.
- The realme GT Neo 5 family (RMX3706, RMX3708, RMX3709, and the Neo 5 SE
  RMX3700, RMX3701) always flashes the modem through the bootloader, on
  any Android, custom Android 17 builds included. It is recognised by the
  firmware or by the phone.
- The version and the model are read from the firmware's own metadata
  when it is unpacked. Folders unpacked by older versions are recognised
  by their name.
- When the firmware does not say its version, you choose the route: the
  CLI asks, and the app shows the choice before Install.
- New method `--method snapdragon-fastbootd` (in the app, the card
  "Snapdragon via fastbootd") flashes everything in fastbootd for any
  firmware.

### Interface

- A quieter look for the new interface: no springy animations, tighter
  navigation, icons instead of arrows and check marks.

## 3.5.1

### Fixes

- A flash into a slot that keeps the layout after a super rebuild now
  writes the empty factory images of `my_company` and `my_preload` there
  too. Before, they stayed empty and the phone did not boot from that slot
  (seen on a Realme GT Neo 5 on the second flash after a rebuild).
- "Stop" works again while fastboot waits for a phone that dropped off USB,
  also on boot, abl and the other critical partitions; mid-write those are
  still never stopped. Before, the button did nothing for up to 8 minutes.
- The computer is kept awake through the desktop (xdg-desktop-portal or
  PowerManagement) where there is no systemd or elogind, and the log says
  whether sleep is blocked.
- The update dialog shows the release notes as readable text in a
  scrolling box of proper size, not one line of raw Markdown.

## 3.5.0

### Super partition

- When the slot a Snapdragon flash switches to has no partitions (Virtual
  A/B after an update, or deleted by an older LFFF), super is rebuilt from
  the firmware's layout: every partition read-only in its group, as from
  the factory. Before, fastbootd recreated them outside their group, and
  system updates failed afterwards. On by default, in the app (Settings →
  Super partition) and in `lfff flash` (`--no-rebuild-super` turns it off).
- `my_company` and `my_preload`, which some regional firmware leaves out,
  get empty factory images instead of being lost (images from Neferon).
  `system_dlkm_oki`, the kernel modules of OxygenOS 16's own kernel that
  OnePlus 15 keeps from the factory and nothing loads since OxygenOS 17, is
  dropped. Any other partition a firmware lacks keeps the old way, with the
  warning below.
- Works on OnePlus 15, whose fastbootd does not list the size of super and
  refuses to give it for a second or two after coming from Android.
- `lfff extract` saves the firmware's partition layout too, so the command
  line can rebuild super as well.

### Command line

- stdout now carries only the result: `download` prints the saved file's
  path, `extract` the folder it made, `devices` one `MODE<TAB>SERIAL` line
  per phone, `extract --list` the entries. Progress, reports, questions and
  errors go to stderr, so `lfff extract "$(lfff download URL)"` works.
  Scripts that read the old stdout need updating.
- Usage errors exit with 2 (`lfff arb` with nothing to read, `lfff flash`
  without a folder, `--channel AB`).
- `flash` without a terminal stops at once instead of asking forever on a
  closed stdin; `extract` without `-o` takes the default folder silently.
- `lfff reboot [system|recovery|bootloader|fastbootd]` and
  `lfff set-slot <a|b>`, which used to be GUI-only.
- `download --md5 <HASH>` checks the archive; `find-ota` prints the hash.
  `extract --checksum` accepts a hash in upper case.

### Fixes

- Reboot buttons in the app now target the selected phone; with two phones
  connected, fastboot rebooted whichever it found first.
- The app no longer hangs for good when the phone is unplugged just before
  a slot switch, a reboot or a wipe: every adb/fastboot call has a timeout.
- A firmware downloaded from the update search is checked against the
  server's MD5, and a damaged one is removed rather than reused.
- Preparing super no longer mistakes a fastboot that did not answer for a
  missing partition (which logged a false warning and skipped the resize).
- A damaged `xbl_config.img` is reported as unknown ARB instead of crashing.
- A partial `extract --partitions` is no longer taken by the app for a full
  extraction of that archive.
- The device poller no longer runs fastboot at the same moment the app
  starts working with the phone.
- When super is not rebuilt and the new slot's partitions are missing, the
  log says so once instead of a warning per partition, and the end of the
  flash tells you to run "Repair updates (OTA)" before each of the next two
  system updates.

## 3.4.0

### Flashing

- Snapdragon phones are flashed entirely in fastbootd: the phone switches
  to the other slot, and the modem and the system go there. There is no
  restart into the bootloader any more — some phones cannot reach it, and a
  flash stopped there could brick them. A flash with a modem but no system
  is refused instead of being sent to the bootloader.
- The old way, with the modem through the bootloader, stays as an explicit,
  not recommended choice: `--method snapdragon-bootloader`, the last card
  of the method dialog, or Settings → Firmware → Modem via bootloader.
- Partitions you choose not to flash (a rooted `init_boot`, a custom
  recovery) are copied from the phone over adb as root before the slot
  switch and written to the new slot, so root survives. If they cannot be
  copied, nothing is flashed.

### Anti-rollback

- The ARB installed on the phone is read from its `xbl_config` over adb as
  root (Magisk: allow the prompt; KernelSU / APatch: grant root to Shell).
  `lfff arb --device` shows it, and compares it with `--firmware-dir`.
- The install compares it with the firmware's: the same ARB needs no
  warning, a higher firmware ARB is warned about with both values, and a
  phone ARB above the firmware's refuses the install. When the phone's ARB
  cannot be read, the ARB step says why.
- `lfff arb` no longer reports a firmware ARB it could not read as 0.

### Interface

- A firmware archive the app downloaded is deleted once unpacked; a .zip
  you picked yourself too, with Settings → Firmware → Delete picked .zip.
- A reworked About page, and links to the LFFF Telegram group and to the
  Realme and OnePlus communities.
- The "Fastbootd not confirmed" dialog is translated; an empty log says so
  instead of showing a dash; History uses its icon instead of an emoji.

---

### Коротко по-русски

- Смартфоны на Snapdragon прошиваются целиком в fastbootd: смартфон
  переключается на другой слот, modem и система ставятся туда. Перезагрузки
  в bootloader больше нет — на некоторых смартфонах он недоступен, и
  прошивка через него могла закончиться «кирпичом».
- Старый способ с modem через bootloader остался как явный выбор с
  пометкой «не рекомендуется».
- Разделы, которые вы не прошиваете (пропатченный `init_boot`, свой
  recovery), копируются со смартфона по adb с root и переносятся на новый
  слот — root не слетает.
- ARB смартфона проверяется перед установкой: одинаковый — без
  предупреждения, у прошивки выше — предупреждение, у смартфона выше —
  установка запрещена. Нужен root для Shell (KernelSU / APatch) или
  разрешение в Magisk.
- Скачанные архивы удаляются после распаковки. Новая вкладка «О
  программе», ссылки на группу LFFF и сообщества Realme и OnePlus.

## 3.3.2

### Fixes

- A phone that does not report its bootloader lock state in fastbootd
  (OnePlus Nord 5) is no longer stopped as "locked": the state is asked on
  its own, and only an explicit "locked" stops the install (#16).
- When the phone stops answering during the cable check, the install page
  says so instead of calling the connection too slow, and no longer
  recommends the cable from the box: OPPO / OnePlus / realme fast-charging
  cables are often poor at data — use a plain USB data cable.

---

### Коротко по-русски

- Смартфон, который в fastbootd не сообщает состояние загрузчика (OnePlus
  Nord 5), больше не считается заблокированным: установку останавливает
  только явное «заблокирован».
- Если смартфон перестал отвечать при проверке кабеля, так и пишется —
  а не «соединение слишком медленное». Родной зарядный кабель больше не
  советуется: нужен обычный кабель для передачи данных.

## 3.3.1

### Firmware search

- Finds a new Android version as soon as it is out: it is offered only as
  an update from the newest build of the one before, so the search now
  asks again from there (OnePlus 15 India gets Android 17). Builds offered
  only as early access are marked beta.
- An update server that hangs no longer slows the search down to minutes:
  it is left out and the others answer.

---

### Коротко по-русски

- Поиск прошивки находит новую версию Android сразу после выхода
  (например, Android 17 для OnePlus 15 India). Сборки раннего доступа
  отмечены «бета».
- Зависший сервер обновлений больше не растягивает поиск на минуты.

## 3.3.0

### Find official firmware

**Install firmware → Firmware** can now ask the OPPO / OnePlus / realme
update servers for the phone's firmware: the model is filled in from the
connected phone, Find lists the builds of every region (newest first, with
region, date, size, security patch and what's new), and Download fetches
and unpacks the chosen one. All 19 regions are asked, under each name the
region's phones use (RMX3709TR, RMX3709EX…), in about 8 seconds. The page
says which region the phone's firmware is from and lists that region's
builds first, marked "your region"; the build the phone runs is marked
installed. A package already in the download folder is opened instead of
downloaded again.

On the command line:

```
lfff find-ota CPH2747                       # every region
lfff find-ota CPH2747 -r EU --changes       # one region, with what's new
lfff find-ota CPH2747 --latest | lfff download -
```

The update-server protocol is ported from Houvven's OplusUpdater as kept
current in the RealmeOS/OplusUpdater-android fork (GPL-3.0); how regions
are combined and answers read follows NeFeroN's LinkResolverDownloader.

### Downloads

- OPPO's signed download links live half an hour. A download that takes
  longer now gets a fresh link and continues where it stopped.
- Under the link field, and while downloading: how long the link still
  works, in amber under five minutes, red once expired.
- Downloading a package again no longer reports the first copy as the
  result, and a finished file is never continued into.

---

### Коротко по-русски

- **Поиск официальной прошивки** в шаге «Прошивка»: модель берётся со
  смартфона, «Найти» за ~8 секунд показывает сборки всех 19 регионов — с
  регионом, датой, размером, патчем и списком изменений. Видно, какой
  регион сейчас на смартфоне: сборки этого региона идут первыми с меткой
  «ваш регион», установленная отмечена. «Скачать» скачивает и распаковывает; если пакет уже
  скачан, он открывается сразу. В командной строке — `lfff find-ota`.
- **Ссылки OPPO** живут полчаса: если загрузка дольше, ссылка обновляется
  сама и загрузка продолжается с того же места.
- Под полем ссылки и во время загрузки — сколько ещё живёт ссылка.

## 3.2.0

### Safer super rebuild (experimental)

Rebuild super (Settings → Experimental) now checks everything before it
touches the phone:

- the firmware's partitions must fit their group on this phone, from the
  image sizes in the payload;
- each partition name may appear only once in the whole layout;
- the built layout is read back — checksums and contents — and compared
  with the plan before it is written;
- the install summary shows the layout that will be written, and Install
  stays off until "I understand: rebuild super" is ticked.

The rules follow MisterZtr's analysis of super on Realme / OnePlus / OPPO
devices, which confirms the layout already in use: groups 4 MiB smaller
than super, 3 metadata slots of 64 KiB, the Virtual A/B flag.

---

### Коротко по-русски

Пересоздание super (Настройки → Экспериментальное) теперь до записи
проверяет, что прошивка влезает, что имена разделов не повторяются, и сверяет
собранную разметку с планом. Перед установкой показывается, какая разметка
будет записана, — нужна отдельная галочка «Понимаю: пересоздать super».
Правила сверены с разбором MisterZtr.

## 3.1.0

### Repair system updates

Phones flashed by versions before 3.0 often cannot install system updates
("Attempting to create duplication partition"): those versions left the
inactive slot's partitions in the wrong group. **Tools → Repair updates (OTA)**
fixes it without root: it restarts the phone into fastbootd, removes the
inactive slot's (empty) partitions and restarts it. Each update switches
slot, so run it once before each of the next two updates and both slots are
healed. It refuses devices without Virtual A/B and updates still in progress.

### New

- **Home** is the start page: the connected phone at a glance (model, mode,
  bootloader, slot, processor, battery), the way into installing, the app's
  version and update, and the project links.
- **Rebuild super** (Settings → Experimental, off by default): before
  flashing a payload .zip, replaces super's layout with the one the firmware
  describes — groups and read-only partitions as from the factory, checked
  against a factory OnePlus 15 layout. Refuses when it would drop partitions
  the firmware does not carry (my_company, my_preload on OnePlus).

### Fixes

- A bootloader hidden as locked (GBL exploit, root hiders) no longer blocks
  installing: Android's "locked" is not trusted, fastboot decides.
- GUI builds on release are cached and faster.

---

### Коротко по-русски

- **Починить обновления (OTA)** в «Инструментах»: если после прошивки
  старыми версиями не ставятся обновления системы, инструмент чинит это без
  root. Запустите его перед каждым из двух следующих обновлений.
- **Главная** — стартовая страница: смартфон, версия, ссылки.
- **Пересоздавать super** (Настройки → Экспериментальное, по умолчанию
  выключено): заводская разметка super из прошивки.
- Загрузчик, скрытый эксплойтом GBL, больше не мешает установке.

## 3.0.0

1.x was a Python script, 2.x brought the Rust GUI; 3.0 rebuilds the
interface so that installing firmware takes a few clicks.

### New interface

- **Install firmware** is one page that completes on its own: drivers are
  checked at start, the firmware is unpacked as soon as it is chosen (or
  downloaded from a link, 4PDA links included), the phone is found without
  a button, and its processor is asked once per model and remembered.
- One confirmation before the install: the ARB or preloader warning, then a
  summary where boot, init_boot, recovery, vendor_boot or any partition can
  be left as it is (e.g. to keep root). Then the install runs by itself:
  restart into fastbootd from any mode, cable check, safety checks, flash.
- Clear results: the time it took, a big green check after the restart, and
  plain words when something stops.
- **Tools** holds everything else (one partition, own builds, restart into a
  mode, slot A/B, connection test, drivers, download/unpack, logs); any tool
  can be pinned to the sidebar.
- **Settings**: appearance, language, download folder, unpacked firmware,
  remembered processors, sound notifications.
- The 2.9 interface stays available as **Classic interface** in Settings.

### Safer installs

- A warning when the firmware is built for another device (regional variants
  of one phone pass).
- The computer is kept awake while flashing, and closing the window
  mid-flash asks first.
- A desktop notification with a sound when the install ends.
- Firmware unpacked once is reused; unpacking can be cancelled.
- A web page saved instead of the firmware is caught with a plain message.

### Fixes

- Dynamic partitions keep their group and attributes: flashing no longer
  breaks the next OTA ("Attempting to create duplication partition").
  Thanks to MisterZtr for the report. Phones flashed by an earlier version
  still need a clean super layout; a builder for it is planned.
- 4PDA `stat/go?url=` links download the firmware, not 4PDA's page.
- The window has an app id: Wayland docks show its icon.

### Packaging

- **macOS: the app now comes from a Homebrew cask.** After upgrading, run
  `brew install --cask librefastbootfirmwareflasher`; it installs the app
  into /Applications together with the `lfff` command. The `lfff` formula is
  the command-line tool on macOS, and both on Linux.
- Slint 1.18.1.

---

### Коротко по-русски

1.x — скрипт на Python, 2.x — GUI на Rust, 3.0 — новый интерфейс: прошивка
ставится в несколько кликов.

- **Установка прошивки** — одна страница, шаги отмечаются сами: драйверы,
  прошивка (zip, папка или ссылка, в том числе с 4PDA — распаковывается
  сразу), смартфон (находится сам), процессор (спрашивается один раз для
  модели).
- Одно окно подтверждения: предупреждение ARB или preloader, затем итог, где
  можно не прошивать boot, init_boot, recovery, vendor_boot и другие разделы
  (например, чтобы сохранить root). Дальше установка идёт сама.
- Понятный результат: время прошивки, зелёная галочка после перезагрузки,
  простые слова, если что-то пошло не так.
- **Инструменты** — всё остальное, любой инструмент можно закрепить в
  боковом меню. **Настройки** — внешний вид, язык, папки, звук.
- Старый интерфейс остался: «Классический интерфейс» в настройках.
- Предупреждение, если прошивка от другого смартфона; компьютер не засыпает
  во время прошивки; закрытие окна посреди прошивки спрашивает
  подтверждение; уведомление со звуком в конце.
- Исправлено: разделы в super сохраняют группу, и OTA после прошивки больше
  не падает (спасибо MisterZtr). Смартфонам, прошитым прошлой версией, нужна
  чистая разметка super — сборщик для неё в планах.
- **macOS:** приложение теперь ставится через cask —
  `brew install --cask librefastbootfirmwareflasher`.
