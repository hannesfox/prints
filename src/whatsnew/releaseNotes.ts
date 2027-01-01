// Neuerungen je Version für den Dialog „Was ist neu“ nach einem Update.
// Beim Release: Eintrag für die neue Version oben ergänzen (mindestens `de`
// und `en`; fehlende Sprachen zeigen Englisch). Kurz halten – 3 bis 7 Punkte,
// aus Sicht der Nutzer, keine technischen Details.
import type { Language } from "@/i18n";

export interface ReleaseNotes {
  version: string;
  notes: Partial<Record<Language, string[]>> & { de: string[]; en: string[] };
}

export const RELEASE_NOTES: ReleaseNotes[] = [
  {
    version: "0.6.0",
    notes: {
      de: [
        "Mehrere Bibliotheken, z. B. privat und Firma: oben in der Seitenleiste umschalten.",
        "Druckzeit und Gewicht groß in der Detailansicht. Fehlt das Gewicht in einer 3MF, schätzt Prints es (≈).",
        "Statistik: Druckzeit und Gewicht nach Monat, Material und Drucker.",
        "G-Code und OBJ werden jetzt auch verwaltet, mit Vorschau und 3D-Ansicht.",
        "Titelbild selbst wählen: eine Datei, ein eigenes Foto oder die aktuelle 3D-Ansicht.",
        "Zuletzt gelöscht: Projekte 30 Tage lang samt Verlauf wiederherstellen.",
        "Sicherungen laufen auf Wunsch automatisch (Einstellungen).",
      ],
      en: [
        "Several libraries, e.g. private and work: switch at the top of the sidebar.",
        "Print time and weight shown large in the detail view. If a 3MF has no weight, Prints estimates it (≈).",
        "Statistics: print time and weight by month, material and printer.",
        "G-code and OBJ files are now managed too, with preview and 3D view.",
        "Choose the cover image: a file, your own photo or the current 3D view.",
        "Recently Deleted: restore projects with their history for 30 days.",
        "Backups can run automatically (Settings).",
      ],
      fr: [
        "Plusieurs bibliothèques, par ex. privée et professionnelle : changez en haut de la barre latérale.",
        "Durée d'impression et poids en grand dans la vue détaillée. Si une 3MF n'indique pas de poids, Prints l'estime (≈).",
        "Statistiques : durée et poids par mois, matériau et imprimante.",
        "Les fichiers G-code et OBJ sont aussi gérés, avec aperçu et vue 3D.",
        "Choisissez l'image de couverture : un fichier, votre photo ou la vue 3D actuelle.",
        "Supprimés récemment : restaurez les projets avec leur historique pendant 30 jours.",
        "Les sauvegardes peuvent être automatiques (Réglages).",
      ],
      es: [
        "Varias bibliotecas, p. ej. privada y de empresa: cambia arriba en la barra lateral.",
        "Tiempo de impresión y peso en grande en la vista de detalle. Si un 3MF no indica el peso, Prints lo estima (≈).",
        "Estadísticas: tiempo y peso por mes, material e impresora.",
        "Ahora también se gestionan archivos G-code y OBJ, con vista previa y vista 3D.",
        "Elige la portada: un archivo, tu propia foto o la vista 3D actual.",
        "Eliminados recientemente: restaura proyectos con su historial durante 30 días.",
        "Las copias de seguridad pueden ser automáticas (Ajustes).",
      ],
      it: [
        "Più librerie, ad es. privata e di lavoro: si cambia in alto nella barra laterale.",
        "Tempo di stampa e peso in grande nella vista dettagli. Se una 3MF non indica il peso, Prints lo stima (≈).",
        "Statistiche: tempo e peso per mese, materiale e stampante.",
        "Ora sono gestiti anche i file G-code e OBJ, con anteprima e vista 3D.",
        "Scegli la copertina: un file, una tua foto o la vista 3D attuale.",
        "Eliminati di recente: ripristina i progetti con la cronologia per 30 giorni.",
        "I backup possono essere automatici (Impostazioni).",
      ],
      pt: [
        "Várias bibliotecas, por ex. pessoal e da empresa: alterne no topo da barra lateral.",
        "Tempo de impressão e peso em destaque nos detalhes. Se um 3MF não indicar o peso, o Prints estima-o (≈).",
        "Estatísticas: tempo e peso por mês, material e impressora.",
        "Arquivos G-code e OBJ agora também são geridos, com prévia e vista 3D.",
        "Escolha a capa: um arquivo, a sua própria foto ou a vista 3D atual.",
        "Apagados recentemente: restaure projetos com o histórico durante 30 dias.",
        "As cópias de segurança podem ser automáticas (Configurações).",
      ],
      pl: [
        "Kilka bibliotek, np. prywatna i firmowa: przełączaj u góry paska bocznego.",
        "Czas druku i waga w dużym formacie w widoku szczegółów. Gdy 3MF nie podaje wagi, Prints ją szacuje (≈).",
        "Statystyki: czas druku i waga według miesiąca, materiału i drukarki.",
        "Obsługiwane są też pliki G-code i OBJ, z podglądem i widokiem 3D.",
        "Wybierz okładkę: plik, własne zdjęcie lub bieżący widok 3D.",
        "Ostatnio usunięte: przywracaj projekty z historią przez 30 dni.",
        "Kopie zapasowe mogą być tworzone automatycznie (Ustawienia).",
      ],
      cs: [
        "Více knihoven, např. soukromá a firemní: přepínejte nahoře v postranním panelu.",
        "Doba tisku a hmotnost velkým písmem v detailu. Pokud 3MF hmotnost neuvádí, Prints ji odhadne (≈).",
        "Statistiky: doba tisku a hmotnost podle měsíce, materiálu a tiskárny.",
        "Nově se spravují i soubory G-code a OBJ, s náhledem a 3D zobrazením.",
        "Zvolte titulní obrázek: soubor, vlastní fotku nebo aktuální 3D pohled.",
        "Nedávno smazané: projekty lze 30 dní obnovit i s historií.",
        "Zálohy mohou běžet automaticky (Nastavení).",
      ],
      hu: [
        "Több könyvtár, pl. magán és céges: váltás az oldalsáv tetején.",
        "A nyomtatási idő és a súly nagyban látszik a részleteknél. Ha egy 3MF nem tartalmaz súlyt, a Prints megbecsüli (≈).",
        "Statisztika: nyomtatási idő és súly hónap, anyag és nyomtató szerint.",
        "Mostantól G-code és OBJ fájlok is kezelhetők, előnézettel és 3D nézettel.",
        "Válassz borítóképet: egy fájlt, saját fotót vagy az aktuális 3D nézetet.",
        "Nemrég törölt: a projektek 30 napig visszaállíthatók az előzményekkel együtt.",
        "A biztonsági mentés automatikusan is futhat (Beállítások).",
      ],
      bs: [
        "Više biblioteka, npr. privatna i poslovna: prebacujte na vrhu bočne trake.",
        "Vrijeme printanja i težina istaknuti u detaljima. Ako 3MF nema težinu, Prints je procjenjuje (≈).",
        "Statistika: vrijeme printanja i težina po mjesecu, materijalu i printeru.",
        "Sada se upravlja i G-code i OBJ datotekama, s pregledom i 3D prikazom.",
        "Odaberite naslovnu sliku: datoteku, vlastitu fotografiju ili trenutni 3D prikaz.",
        "Nedavno obrisano: vratite projekte s historijom u roku od 30 dana.",
        "Sigurnosne kopije mogu se praviti automatski (Postavke).",
      ],
      uk: [
        "Кілька бібліотек, напр. приватна й робоча: перемикайте вгорі бічної панелі.",
        "Час друку й вага великим шрифтом у деталях. Якщо у 3MF немає ваги, Prints оцінює її (≈).",
        "Статистика: час друку й вага за місяцем, матеріалом і принтером.",
        "Тепер підтримуються й файли G-code та OBJ, з мініатюрою і 3D-переглядом.",
        "Оберіть обкладинку: файл, власне фото або поточний 3D-вигляд.",
        "Нещодавно видалені: відновлюйте проєкти з історією протягом 30 днів.",
        "Резервні копії можуть створюватися автоматично (Налаштування).",
      ],
      ja: [
        "複数のライブラリ（個人用と仕事用など）に対応。サイドバー上部で切り替えられます。",
        "詳細画面に印刷時間と重量を大きく表示。3MF に重量がない場合は Prints が推定します（≈）。",
        "統計：月、材料、プリンターごとの印刷時間と重量。",
        "G-code と OBJ ファイルにも対応。プレビューと 3D 表示が使えます。",
        "カバー画像を選択可能：ファイル、自分の写真、現在の 3D 表示。",
        "最近削除した項目：プロジェクトを履歴ごと 30 日間復元できます。",
        "バックアップを自動で実行できます（設定）。",
      ],
      zh: [
        "支持多个资料库（如个人和公司）：在侧边栏顶部切换。",
        "详情页以大字显示打印时间和重量。若 3MF 中没有重量，Prints 会估算（≈）。",
        "统计：按月份、材料和打印机查看打印时间与重量。",
        "现在也可管理 G-code 和 OBJ 文件，带预览和 3D 视图。",
        "自选封面：某个文件、自己的照片或当前 3D 视图。",
        "最近删除：30 天内可恢复项目及其历史记录。",
        "备份可自动运行（设置）。",
      ],
    },
  },
  {
    version: "0.5.0",
    notes: {
      de: [
        "Dateien und ganze Ordner einfach aufs Fenster ziehen – Prints legt Projekte an, die Originale bleiben, wo sie sind.",
        "Intelligente Alben: Suche und Filter als Album in der Seitenleiste sichern.",
        "Duplikate finden: Dateien mit identischem Inhalt auf einen Blick.",
        "Symbol in der Menüleiste bzw. Taskleiste mit „Zuletzt hinzugefügt“ – Prints läuft nach dem Schließen im Hintergrund weiter.",
        "Sicherung der ganzen Bibliothek samt Verlauf als ZIP (Einstellungen → Bibliothek).",
        "Prints spricht jetzt 12 Sprachen, darunter Englisch, Ungarisch, Bosnisch und Tschechisch.",
        "Mehr Sicherheit beim Öffnen fremder Dateien.",
      ],
      en: [
        "Just drag files or whole folders onto the window – Prints creates projects and leaves the originals where they are.",
        "Smart albums: save a search and filters as an album in the sidebar.",
        "Find duplicates: files with identical content at a glance.",
        "Icon in the menu bar or taskbar with “Recently Added” – Prints keeps running in the background after closing.",
        "Back up the whole library including history as a ZIP (Settings → Library).",
        "Prints now speaks 12 languages, including German, Hungarian, Bosnian and Czech.",
        "Safer handling of files from other sources.",
      ],
      hu: [
        "Egyszerűen húzz fájlokat vagy teljes mappákat az ablakra – a Prints projekteket hoz létre, az eredetik a helyükön maradnak.",
        "Intelligens albumok: mentsd a keresést és a szűrőket albumként az oldalsávba.",
        "Duplikátumok keresése: az azonos tartalmú fájlok egy pillantással.",
        "Ikon a menüsorban vagy a tálcán „Nemrég hozzáadott” listával – bezárás után a Prints a háttérben fut tovább.",
        "A teljes könyvtár mentése az előzményekkel együtt ZIP-fájlba (Beállítások → Könyvtár).",
        "A Prints mostantól 12 nyelven beszél, köztük magyarul, bosnyákul és csehül.",
        "Nagyobb biztonság idegen fájlok megnyitásakor.",
      ],
      bs: [
        "Jednostavno prevucite datoteke ili cijele foldere na prozor – Prints kreira projekte, a originali ostaju na svom mjestu.",
        "Pametni albumi: sačuvajte pretragu i filtere kao album u bočnoj traci.",
        "Pronalaženje duplikata: datoteke s identičnim sadržajem na prvi pogled.",
        "Ikona u traci menija ili traci zadataka s „Nedavno dodano“ – Prints nakon zatvaranja nastavlja raditi u pozadini.",
        "Sigurnosna kopija cijele biblioteke s historijom kao ZIP (Postavke → Biblioteka).",
        "Prints sada govori 12 jezika, među njima bosanski, mađarski i češki.",
        "Veća sigurnost pri otvaranju tuđih datoteka.",
      ],
      cs: [
        "Stačí přetáhnout soubory nebo celé složky do okna – Prints vytvoří projekty a originály zůstanou na svém místě.",
        "Chytrá alba: uložte hledání a filtry jako album v postranním panelu.",
        "Hledání duplicit: soubory se shodným obsahem na první pohled.",
        "Ikona v řádku nabídek nebo na hlavním panelu s „Nedávno přidané“ – Prints po zavření běží dál na pozadí.",
        "Záloha celé knihovny včetně historie jako ZIP (Nastavení → Knihovna).",
        "Prints nyní mluví 12 jazyky, mimo jiné česky, maďarsky a bosensky.",
        "Vyšší bezpečnost při otevírání cizích souborů.",
      ],
      es: [
        "Arrastra archivos o carpetas completas a la ventana: Prints crea proyectos y los originales se quedan donde están.",
        "Álbumes inteligentes: guarda una búsqueda y sus filtros como álbum en la barra lateral.",
        "Buscar duplicados: los archivos con contenido idéntico, de un vistazo.",
        "Icono en la barra de menús o de tareas con «Añadidos recientemente»: Prints sigue en segundo plano al cerrar.",
        "Copia de seguridad de toda la biblioteca con su historial en un ZIP (Ajustes → Biblioteca).",
        "Prints ya habla 12 idiomas, entre ellos español, francés e italiano.",
        "Más seguridad al abrir archivos de otras fuentes.",
      ],
      fr: [
        "Glissez simplement des fichiers ou des dossiers entiers sur la fenêtre – Prints crée les projets, les originaux restent en place.",
        "Albums intelligents : enregistrez une recherche et ses filtres comme album dans la barre latérale.",
        "Trouver les doublons : les fichiers au contenu identique en un coup d’œil.",
        "Icône dans la barre des menus ou des tâches avec « Ajoutés récemment » – Prints continue en arrière-plan après fermeture.",
        "Sauvegarde de toute la bibliothèque avec l’historique au format ZIP (Réglages → Bibliothèque).",
        "Prints parle désormais 12 langues, dont le français, l’espagnol et l’italien.",
        "Plus de sécurité à l’ouverture de fichiers d’autres sources.",
      ],
      it: [
        "Trascina file o intere cartelle sulla finestra: Prints crea i progetti e gli originali restano dove sono.",
        "Album smart: salva una ricerca e i filtri come album nella barra laterale.",
        "Trova i duplicati: i file con contenuto identico a colpo d’occhio.",
        "Icona nella barra dei menu o delle applicazioni con «Aggiunti di recente»: Prints resta attivo in background dopo la chiusura.",
        "Backup dell’intera libreria con la cronologia in un file ZIP (Impostazioni → Libreria).",
        "Prints ora parla 12 lingue, tra cui italiano, spagnolo e francese.",
        "Maggiore sicurezza nell’apertura di file di altre fonti.",
      ],
      pl: [
        "Po prostu przeciągnij pliki lub całe foldery na okno – Prints utworzy projekty, a oryginały zostaną na miejscu.",
        "Inteligentne albumy: zapisz wyszukiwanie i filtry jako album w pasku bocznym.",
        "Wyszukiwanie duplikatów: pliki o identycznej zawartości na pierwszy rzut oka.",
        "Ikona na pasku menu lub pasku zadań z „Ostatnio dodane” – po zamknięciu Prints działa dalej w tle.",
        "Kopia zapasowa całej biblioteki z historią jako ZIP (Ustawienia → Biblioteka).",
        "Prints mówi teraz w 12 językach, w tym po polsku, czesku i węgiersku.",
        "Większe bezpieczeństwo przy otwieraniu obcych plików.",
      ],
      pt: [
        "Basta arrastar arquivos ou pastas inteiras para a janela – o Prints cria os projetos e os originais ficam onde estão.",
        "Álbuns inteligentes: salve uma pesquisa e os filtros como álbum na barra lateral.",
        "Encontrar duplicados: arquivos com conteúdo idêntico num relance.",
        "Ícone na barra de menus ou de tarefas com “Adicionados recentemente” – o Prints continua em segundo plano após fechar.",
        "Backup da biblioteca inteira com o histórico em ZIP (Configurações → Biblioteca).",
        "O Prints agora fala 12 idiomas, incluindo português, espanhol e francês.",
        "Mais segurança ao abrir arquivos de outras fontes.",
      ],
      uk: [
        "Просто перетягніть файли або цілі теки у вікно – Prints створить проєкти, а оригінали залишаться на своїх місцях.",
        "Розумні альбоми: збережіть пошук і фільтри як альбом на бічній панелі.",
        "Пошук дублікатів: файли з однаковим вмістом одразу перед очима.",
        "Значок у рядку меню або на панелі завдань зі списком «Нещодавно додані» – після закриття Prints далі працює у фоні.",
        "Резервна копія всієї бібліотеки з історією як ZIP (Налаштування → Бібліотека).",
        "Prints тепер розмовляє 12 мовами, зокрема англійською, польською та чеською.",
        "Більше безпеки під час відкриття чужих файлів.",
      ],
      zh: [
        "只需将文件或整个文件夹拖到窗口上——Prints 会创建项目，原始文件保留在原处。",
        "智能相簿：将搜索和筛选存储为侧边栏中的相簿。",
        "查找重复文件：内容相同的文件一目了然。",
        "菜单栏或任务栏图标，含“最近添加”——关闭窗口后 Prints 会在后台继续运行。",
        "将整个资料库连同历史备份为 ZIP（设置 → 资料库）。",
        "Prints 现支持 12 种语言，包括简体中文和日语。",
        "打开来自其他来源的文件时更安全。",
      ],
      ja: [
        "ファイルやフォルダをウィンドウにドラッグするだけ。Prints がプロジェクトを作成し、元のファイルはそのまま残ります。",
        "スマートアルバム：検索とフィルタをサイドバーのアルバムとして保存できます。",
        "重複の検出：同じ内容のファイルがひと目でわかります。",
        "メニューバー／タスクバーのアイコンと「最近追加した項目」。ウィンドウを閉じても Prints はバックグラウンドで動作します。",
        "ライブラリ全体を履歴ごと ZIP でバックアップ（設定 → ライブラリ）。",
        "Prints は日本語を含む 12 言語に対応しました。",
        "他から入手したファイルを開くときの安全性が向上しました。",
      ],
    },
  },
];

/** Vergleicht „1.2.3“-Versionen numerisch (Vorabzusätze wie „-beta“ werden ignoriert). */
export function compareVersions(a: string, b: string): number {
  const parts = (v: string) => v.split("-")[0]!.split(".").map((x) => Number.parseInt(x, 10) || 0);
  const pa = parts(a);
  const pb = parts(b);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const d = (pa[i] ?? 0) - (pb[i] ?? 0);
    if (d !== 0) return Math.sign(d);
  }
  return 0;
}

export interface ShownNotes {
  version: string;
  items: string[];
}

/**
 * Neuerungen aller Versionen nach `lastSeen` bis einschließlich `current`,
 * neueste zuerst, in der gewünschten Sprache (sonst Englisch).
 */
export function notesSince(
  lastSeen: string,
  current: string,
  language: Language,
  all: ReleaseNotes[] = RELEASE_NOTES,
): ShownNotes[] {
  return all
    .filter((r) => compareVersions(r.version, lastSeen) > 0 && compareVersions(r.version, current) <= 0)
    .sort((a, b) => compareVersions(b.version, a.version))
    .map((r) => ({ version: r.version, items: r.notes[language] ?? r.notes.en }));
}
