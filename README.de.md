<div align="center">

[English](README.md) · **Deutsch**

<img src="docs/art/banner-de.svg" width="100%" alt="TaskDeck: Dein Rechner treibt irgendwas. Finden wir raus, was.">

<br><br>

![Lizenz: MIT](https://img.shields.io/badge/Lizenz-MIT-7c5cff?style=flat-square)
![Plattform: Linux](https://img.shields.io/badge/Linux-Arch_%7C_Debian_%7C_Fedora_%7C_openSUSE-0f7c93?style=flat-square)
![Gemacht mit Rust und egui](https://img.shields.io/badge/Gemacht_mit-Rust_%2B_egui-cf5a22?style=flat-square)
![Version 1.2.0](https://img.shields.io/badge/Version-1.2.0-28a745?style=flat-square)
[![Spendier mir einen Kaffee](https://img.shields.io/badge/Spendier_mir_einen_Kaffee-ffdd00?style=flat-square&logo=buymeacoffee&logoColor=black)](https://buymeacoffee.com/elbecode)
[![Website](https://img.shields.io/badge/Web-www.elbecode.dev-22b8cf?style=flat-square)](https://www.elbecode.dev)
[![Ein Fork von taskman](https://img.shields.io/badge/Fork_von-aufkrawall%2Ftaskman-555555?style=flat-square)](https://github.com/aufkrawall/taskman)

[**Installieren**](#-installieren) · [**Umschauen**](#-ein-kleiner-rundgang) · [**Was ist neu**](#-was-sich-gegenüber-dem-original-geändert-hat) · [**Ist das sicher?**](#-ein-taskmanager-mit-manieren) · [**Fragen**](#-häufig-gefragt)

</div>

## 👋 Hallo!

<img src="docs/art/pulsi.svg" align="right" width="132" alt="Pulsi, das TaskDeck-Maskottchen: ein kleiner neugieriger Monitor">

Der Lüfter dreht hoch. Die Maus wird zäh. Irgendetwas frisst 6 GB Arbeitsspeicher und hat *nicht* vor, sich vorzustellen.

**TaskDeck zeigt dir, wer es ist, wie viel Hunger es hat, und lässt dich höflich die Tür aufhalten.** (Der Kleine rechts ist Pulsi. Pulsi passt auf.) Prozesse, Live-Graphen, Autostart, Dienste: alles in einem Fenster, in ruhigen Glasfarben statt als Tabelle von 1998.

<div align="center">
<img src="docs/images/de/hero.webp" width="900" alt="Die Seite Prozesse mit Apps und Hintergrundprozessen, links Live-Anzeigen der Geräte und rechts Angaben zur ausgewählten App">
</div>

> [!NOTE]
> **TaskDeck ist ein Fork von [taskman](https://github.com/aufkrawall/taskman) von [aufkrawall](https://github.com/aufkrawall).** Der Motor, die Messung, das ganze solide Fundament: Das ist diese Arbeit, und sie ist großartig. Wir haben Version 0.1.49 genommen, sie auf einen Linux-Schreibtisch gestellt, das Haus neu gestrichen und ein paar Zimmer angebaut. Unter Windows nimm bitte das Original.

## 🏠 Ein kleiner Rundgang

| | |
|:---:|:---:|
| <img src="docs/images/de/perf.webp" alt="CPU-Graph mit Temperatur und Takt"> | <img src="docs/images/de/cores.webp" alt="Ein Graph für jeden der 24 logischen Prozessoren"> |
| **Der Maschinenraum: Leistung**<br>Graphen, die gleiten statt zu hoppeln. Jetzt mit CPU-Temperatur, damit du weißt, *warum* es so klingt. | **Der Chor: alle Kerne**<br>Ein Knopf, 24 kleine Graphen. Finde den einen Kern, der alles macht, während 23 zuschauen. |
| <img src="docs/images/de/gpu.webp" alt="Grafikkartenseite mit Einheiten und Grafikspeicher"> | <img src="docs/images/de/mem.webp" alt="Speicherseite mit Verlauf und Aufteilung"> |
| **Das Atelier: GPU**<br>Last, Grafikspeicher, Temperatur. In ruhigem Blau, denn Orange sah so besorgt aus. | **Die Speisekammer: Arbeitsspeicher**<br>Was belegt ist, was zwischengelagert wird, was noch frei ist. Nein, „freier RAM“ ist kein verschwendeter RAM. |
| <img src="docs/images/de/history.webp" alt="CPU-Zeit je Programm seit Beginn der Aufzeichnung"> | <img src="docs/images/de/startup.webp" alt="Programme, die mit dem Desktop starten, aktiviert oder deaktiviert"> |
| **Das Tagebuch: App-Verlauf**<br>Wer hat die meiste CPU-Zeit verbraucht? Skripte werden jetzt einzeln gezählt, Python kann sich nicht mehr hinter Python verstecken. | **Die Wecker: Autostart**<br>Wer mit deinem Desktop aufsteht und wer ausschlafen darf. |
| <img src="docs/images/de/services.webp" alt="Liste der Systemdienste mit Status und Starttyp"> | <img src="docs/images/de/details.webp" alt="Prozessbaum mit PID, Benutzer und Speicher"> |
| **Der Heizungskeller: Dienste**<br>Starten, beenden, aktivieren, deaktivieren. Vorher fragt dein Desktop nach dem Passwort. | **Das Familienalbum: Details**<br>Der komplette Prozessbaum. Endlich siehst du, wer wen gestartet hat und wer die Verantwortung trägt. |

### 🖱️ Rechtsklick, und es passiert was

<div align="center">
<img src="docs/images/de/menu.webp" width="820" alt="Kontextmenü eines Prozesses mit Beenden, Priorität, Affinität, Speicherabbild und mehr">
</div>

Beenden, samt Familie beenden, einfrieren, die Priorität anstupsen, auf bestimmte Kerne festnageln, die Datei finden oder das Internet fragen, was um Himmels willen das ist.

### 🏷️ Der Name gefällt dir nicht? Ändere ihn.

Nenn es *CyberDeck*, *Kommandobrücke* oder *Günther*. Klick auf den kleinen Stift neben dem Namen, mach einen Rechtsklick auf die Titelleiste oder nimm die Einstellungen. Seitenleiste, Fenstertitel und Startmenü ziehen mit.

| 1. Stift anklicken | 2. Tippen | 3. Fertig |
|:---:|:---:|:---:|
| <img src="docs/images/en/pencil.webp" width="270" alt="Neben dem Namen erscheint ein Stift"> | <img src="docs/images/de/rename.webp" width="270" alt="Der Dialog zum Umbenennen"> | <img src="docs/images/de/renamed.webp" width="270" alt="In der Seitenleiste steht jetzt CyberDeck"> |

### 🎨 Such dir deine Stimmung aus

Aurora, Ozean, Wald, Bernstein oder Rose, jeweils dunkel und hell. Unter KDE Plasma leiht sich **Desktop** die Akzentfarbe, die du dort schon gewählt hast. Und das neue **Über**-Fenster sitzt direkt in der Seitenleiste, ganz ohne Scrollen durch die Einstellungen.

<div align="center">
<img src="docs/images/de/colors.webp" width="820" alt="Vier Farbthemen auf der Leistungsseite: Ozean, Bernstein, Rose und ein helles Wald">
</div>

| Einstellungen → Design | Seitenleiste → Über |
|:---:|:---:|
| <img src="docs/images/de/themes.webp" width="380" alt="Die Farbthema-Knöpfe in den Einstellungen"> | <img src="docs/images/de/about.webp" width="380" alt="Das Über-Fenster"> |

### ☀️ Für Menschen, die die Vorhänge aufmachen

<div align="center">
<img src="docs/images/de/light.webp" width="820" alt="Die Seite Prozesse im hellen Design"><br>
<sub>Alle Bilder stammen von einem Vorführrechner namens <code>cachy-demo</code> mit einem Benutzer namens <code>demo</code>.</sub>
</div>

## ✨ Was sich gegenüber dem Original geändert hat

Ausgangspunkt ist taskman 0.1.49. Das macht TaskDeck unter Linux anders.

| | Original | TaskDeck |
|---|---|---|
| **Zuhause** | Zuerst Windows, Linux nebenbei | Linux, abgestimmt auf CachyOS mit KDE Plasma |
| **Aussehen** | Stil von Windows 11 | Runde Glasflächen, ein tiefblaues dunkles Design mit sanftem violettem und türkisem Licht, ein blassblaues helles |
| **Fenster** | Titelleiste des Systems | Eigene Titelleiste mit drei freundlichen Punkten, die beim Überfahren sagen, was sie tun |
| **Seitenleiste** | Seitenliste | Seitenliste mit farbigen Symbolen und Live-Anzeigen für CPU, Speicher, Laufwerke, Netzwerk und GPU |
| **Rechte Spalte** | | Angaben zum ausgewählten Prozess und die größten CPU-Verbraucher, in breiten Fenstern |
| **Name** | taskman | TaskDeck, oder wie du magst |

<details open>
<summary><b>🆕 Hinzugefügt</b></summary>

- Dienste aktivieren und deaktivieren, mit Passwortabfrage durch Polkit
- Die letzten 30 Protokollzeilen eines ausgewählten Dienstes (Fenster ab 1420 px)
- CPU-Temperatur
- Knöpfe zum Umschalten zwischen dem Gesamtgraphen und einem Graphen je Kern
- Gruppierte Hintergrundprozesse: all die Helfer von `akonadi`, `gvfs` und den Portalen teilen sich je eine Zeile
- Eigener Programmname
- Zahnrad- und Terminal-Symbole für Prozesse ohne Icon

</details>

<details>
<summary><b>💅 Verbessert</b></summary>

- Graphen gleiten ohne Sprünge von Messung zu Messung
- Die Messung unter Linux braucht rund ein Drittel weniger Rechenzeit (die gleitenden Graphen kosten etwas, solange du zusiehst)
- Größere Schrift, höhere Zeilen und deine KDE-Systemschrift
- Ruhigere Tabellen: sanfte Tönung statt Farbblöcke, gedimmte Nullen, keine abgeschnittenen Überschriften
- Speicher unter 1 GB in MB, darüber in GB
- Starttypen der Dienste auf Deutsch, lange Namen lesbar
- Der CPU-Graph wächst mit dem Fenster, Laufwerke heißen nach ihrem Gerät

</details>

<details>
<summary><b>🔧 Behoben</b></summary>

- Autostart-Einträge, die dein Desktop nie startet, gelten nicht mehr als aktiv
- Programme, die über Python, Node, Java oder eine Shell laufen, werden im App-Verlauf einzeln gezählt
- Viel mehr Programme zeigen ihr echtes Icon
- Virtualisierung und Plattform zeigen eine Antwort statt eines Strichs, wo das System sie kennt
- CPU und Speicher bleiben in kleinen Fenstern sichtbar
- Pfeile in der F1-Hilfe, Kontrast im hellen Design, „Animationen aus“ wird beachtet

</details>

<details>
<summary><b>🧹 Entfernt</b></summary>

- Die Treiber-Seite, die unter Linux nichts zu zeigen hatte

</details>

Die lange Fassung steht im [Änderungsprotokoll](CHANGELOG.md) (auf Englisch).

## 📦 Installieren

Ein Skript für (fast) jedes Linux. Es findet heraus, was du benutzt, holt die passende Datei vom neuesten Release, prüft sie und installiert sie:

```sh
curl -LO https://github.com/elbecode-dev/TaskDeck/releases/latest/download/install-taskdeck.sh
bash install-taskdeck.sh
```

| Du benutzt | Du bekommst | Ausprobiert auf |
|---|---|---|
| CachyOS, Arch, Manjaro, EndeavourOS | pacman-Paket | CachyOS |
| Debian, Ubuntu, Mint, Pop!_OS | `.deb` | Debian 13, Ubuntu 24.04 |
| Fedora, openSUSE | `.rpm` | Fedora, openSUSE Tumbleweed |
| SteamOS, Silverblue, Systeme ohne systemd | eine Kopie nur für dich in `~/.local` | |
| alles andere mit glibc | das tragbare Archiv | |

Danach findest du **TaskDeck** im Anwendungsmenü. Lieber von Hand? Alle Dateien liegen auf der [Release-Seite](https://github.com/elbecode-dev/TaskDeck/releases/latest), jede mit Prüfsumme. Unter Arch kannst du auch selbst bauen: Repository klonen und in `packaging/arch` `makepkg -si` ausführen.

> [!IMPORTANT]
> Eine Systeminstallation schaltet auch einen kleinen Hintergrunddienst ein, `taskdeck-core`. Er läuft mit Root-Rechten und erledigt die privilegierten Aufgaben, damit nicht ständig nach einem Passwort gefragt wird. Wenn du ihn nicht möchtest: `sudo systemctl disable --now taskdeck-core`. TaskDeck läuft auch ohne ihn, ein Update schaltet ihn aber wieder ein. `bash install-taskdeck.sh --local` installiert ohne ihn.

| Ich möchte … | Dann … |
|---|---|
| **aktualisieren** | das Skript noch einmal ausführen |
| **Tschüss sagen** | `bash install-taskdeck.sh --uninstall`. Wir sind nicht böse! |
| **erst sehen, was passiert** | `--dry-run` anhängen |

**Du kommst von 1.0.0?** Das Paket hieß früher `taskman`. Antworte mit Ja, wenn dein Paketmanager es ersetzen möchte; deine Einstellungen bleiben.

## 🤝 Ein Taskmanager mit Manieren

- **Er fragt, bevor er etwas kaputt macht.** Mehrere Prozesse beenden oder einen Dienst deaktivieren braucht dein Ja.
- **Er erfindet keine Zahlen.** Was sich nicht messen lässt, zeigt „—“ und keine beruhigende Null.
- **Kein Konto, keine Werbung, kein Tracking.** Ins Netz geht es nur, wenn *du* auf einen Link oder „Online suchen“ klickst.
- **Kein Root für das Fenster.** Die Oberfläche läuft unter deinem Konto. Privilegiertes geht über Polkit oder den kleinen Dienst.

## 💬 Häufig gefragt

**Wird mein Rechner danach schneller?**<br>
Nur, wenn du das beendest, was ihn langsam macht. TaskDeck zeigt drauf, du entscheidest.

**Darf ich alles beenden?**<br>
Du darfst es versuchen. Dein Desktop wird eine Meinung dazu haben.

**Läuft es unter Windows?**<br>
Der Windows-Code des Originals ist noch enthalten, aber wir testen und liefern ihn nicht. Nimm bitte [das Original](https://github.com/aufkrawall/taskman).

**Wayland?**<br>
Ja. „Immer im Vordergrund“ und das Merken der Fensterposition sind dort Sache deines Compositors, zum Beispiel als KWin-Fensterregel.

**Warum steht irgendwo noch `taskman`?**<br>
Deine Einstellungen bleiben in `~/.config/taskman`, und `taskman` startet weiterhin TaskDeck, damit nichts von früher kaputtgeht.

## ⌨️ Für Tastaturmenschen

| Tasten | Wirkung |
|---|---|
| <kbd>Strg</kbd>+<kbd>1</kbd> … <kbd>9</kbd> | Zu einer Seite springen |
| <kbd>Strg</kbd>+<kbd>F</kbd> | Prozesse suchen |
| <kbd>Strg</kbd>+<kbd>N</kbd> | Neuen Task ausführen |
| <kbd>Strg</kbd>+<kbd>,</kbd> | Einstellungen |
| <kbd>Entf</kbd> | Ausgewählte Prozesse beenden (fragt vorher) |
| <kbd>F5</kbd> | Aktualisieren |
| <kbd>F1</kbd> | Alle Tastenkürzel anzeigen |

## 🛠️ Mithelfen

Fehler gefunden oder eine Idee? [Schreib ein Issue](https://github.com/elbecode-dev/TaskDeck/issues), auf Deutsch oder Englisch. Tritt der Fehler auch im Original auf, freut man sich dort sicher ebenfalls über Bescheid.

Wie man baut und testet, steht in der [englischen Fassung](README.md#%EF%B8%8F-lend-a-hand).

## ☕ Sprit für Pulsi

TaskDeck ist kostenlos und bleibt es. Keine Bezahlversion, keine gesperrten Knöpfe, kein „Jetzt upgraden, um diesen Prozess zu beenden“.

Aber falls es dir schon einmal geholfen hat, den Speicherfresser zu erwischen, kannst du mir einen Kaffee ausgeben. Er wird fast verlustfrei in Abende voller Fehlersuche umgewandelt.

<div align="center">

<a href="https://buymeacoffee.com/elbecode"><img src="docs/art/coffee-qr.webp" width="240" alt="QR-Code zu buymeacoffee.com/elbecode, in der Mitte eine zwinkernde Kaffeetasse"></a>

**[☕ buymeacoffee.com/elbecode](https://buymeacoffee.com/elbecode)**

<sub>Scannen oder anklicken. Danke! 💜 (Dieser Kaffee landet bei TaskDeck. Die Links für das Original stehen gleich darunter.)</sub>

</div>

## 💜 Danke

- **[aufkrawall](https://github.com/aufkrawall)** hat [taskman](https://github.com/aufkrawall/taskman) geschrieben, das Fundament für alles hier, und den Fork [egui-clearcpu](https://github.com/aufkrawall/egui-clearcpu), der es so gestochen scharf zeichnet. Wenn dir TaskDeck Freude macht, unterstütze doch diese Arbeit: [GitHub Sponsors](https://github.com/sponsors/aufkrawall) · [Ko-fi](https://ko-fi.com/aufkrawall) · [Buy Me a Coffee](https://buymeacoffee.com/aufkrawall)
- **TaskDeck** wird weiterentwickelt von **Christian** ([elbecode-dev](https://github.com/elbecode-dev)), mit Hilfe von Claude. Kontakt: [christiangit@icloud.com](mailto:christiangit@icloud.com) · [Spendier mir einen Kaffee](https://buymeacoffee.com/elbecode)

<div align="center">

<br>

**Schön, dass du da warst! Bitte schließ beim Gehen deine Tabs.**

<sub>© 2026 aufkrawall · © 2026 Christian (elbecode-dev) · <a href="LICENSE">MIT-Lizenz</a></sub>

</div>
