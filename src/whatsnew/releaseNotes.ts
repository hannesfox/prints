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
