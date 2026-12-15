(() => {
  "use strict";

  // --- Translations (RU / EN) ---
  const I18N = {
    ru: {
      nav_home: "Главная",
      nav_wave: "Моя волна",
      nav_search: "Поиск",
      nav_library: "Медиатека",
      nav_likes: "Мне нравится",
      nav_dislikes: "Дизлайки",
      nav_playlists: "Плейлисты",
      nav_artists: "Артисты",
      nav_albums: "Альбомы",
      nav_history: "История",
      language: "Язык",
      search_placeholder: "Треки, артисты, альбомы…",
      queue_title: "Очередь",
      queue_clear: "Очистить",
      queue_cleared: "Очередь очищена",
      queue_empty: "Очередь пуста",
      play_next: "Играть следующим",
      more_actions: "Действия",
      copy_link: "Скопировать ссылку",
      link_copied: "Ссылка скопирована",
      add_to_playlist: "Добавить в плейлист",
      added_to_playlist: "Добавлено в плейлист",
      remove_from_playlist: "Убрать из плейлиста",
      removed_from_playlist: "Удалено из плейлиста",
      create_playlist: "Новый плейлист",
      create_playlist_placeholder: "Название плейлиста…",
      create_btn: "Создать",
      cancel_btn: "Отмена",
      delete_playlist: "Удалить плейлист",
      delete_playlist_confirm: "Удалить этот плейлист из Яндекс Музыки? Это действие нельзя отменить.",
      delete_btn: "Удалить",
      playlist_created: "Плейлист создан",
      playlist_deleted: "Плейлист удалён",
      go_to_artist: "Перейти к артисту",
      go_to_album: "Перейти к альбому",
      save_album: "Сохранить альбом",
      saved_album: "В сохранённых",
      gate_artists_title: "Любимые артисты",
      gate_artists_desc: "Войдите в Яндекс, чтобы видеть артистов, на которых вы подписаны.",
      no_artists_title: "Нет любимых артистов",
      no_artists_desc: "Подписывайтесь на артистов — они появятся здесь.",
      gate_albums_title: "Сохранённые альбомы",
      gate_albums_desc: "Войдите в Яндекс, чтобы открывать сохранённые альбомы.",
      no_albums_title: "Нет сохранённых альбомов",
      no_albums_desc: "Сохраняйте понравившиеся альбомы, и они появятся в этом разделе.",
      filter_placeholder: "Фильтр по названию или артисту…",
      sort_default: "По порядку",
      sort_title: "По названию",
      sort_artist: "По артисту",
      sort_duration: "По длительности",
      sleep_timer: "Таймер сна",
      sleep_off: "Выключить таймер",
      sleep_15: "15 минут",
      sleep_30: "30 минут",
      sleep_45: "45 минут",
      sleep_60: "60 минут",
      sleep_end_track: "До конца трека",
      sleep_set_toast: "Таймер сна установлен",
      sleep_off_toast: "Таймер сна выключен",
      mini_player_tip: "Мини-плеер поверх окон (Ctrl+M)",
      mini_expand_tip: "Развернуть плеер (Ctrl+M)",
      wave_lbl_div: "Характер",
      wave_lbl_mood: "Настроение",
      wave_lbl_lang: "Язык",
      wave_mood_all: "Любое",
      wave_mood_active: "Бодрое",
      wave_mood_fun: "Весёлое",
      wave_mood_calm: "Спокойное",
      wave_mood_sad: "Грустное",
      wave_lang_any: "Любой",
      wave_lang_russian: "Русский",
      wave_lang_not_russian: "Иностранный",
      wave_lang_without_words: "Без слов",
      set_crossfade: "Кроссфейд между треками",
      set_crossfade_desc: "Плавное наложение конца текущего трека на начало следующего (0 с = бесшовный Gapless).",
      set_off: "Выкл",
      set_output_dev: "Устройство вывода",
      set_output_dev_desc: "Выбор наушников, колонок или системного устройства по умолчанию.",
      set_dev_default: "По умолчанию (система)",
      set_restore_sess: "Запоминать последнюю сессию",
      set_restore_sess_desc: "Восстанавливает последний трек, очередь и позицию при повторном запуске Onda.",
      set_sec_eq: "Эквалайзер (5 полос DSP)",
      set_eq_enable: "Включить эквалайзер",
      set_eq_desc: "Применяется в реальном времени прямо в аудиопотоке Rust.",
      eq_flat: "Плоский",
      eq_bass: "Бас",
      eq_vocal: "Вокал",
      eq_electronic: "Электроника",
      eq_rock: "Рок",
      eq_acoustic: "Акустика",
      eq_custom: "Свой",
      set_wave_mood: "Настроение волны",
      set_wave_lang: "Язык треков в волне",
      set_sec_windows: "Интеграция с Windows и Discord",
      set_close_tray: "Сворачивать в системный трей",
      set_close_tray_desc: "При нажатии на крестик окно скрывается в трей, а музыка продолжает играть.",
      set_discord_rpc: "Discord Rich Presence",
      set_discord_rpc_desc: "Показывать текущий трек, обложку и прогресс в статусе Discord.",
      set_discord_cid: "Свой Discord Client ID (опционально)",
      set_discord_cid_desc: "Оставьте пустым для стандартного ID или укажите свой ID приложения Discord.",
      kbd_mini: "Мини-плеер",
      nothing_playing: "Ничего не воспроизводится",
      pick_track: "Выберите трек или включите Мою волну",
      sign_in: "Войти в Яндекс",
      login_open: "Окно входа открыто",
      waiting_login: "Ожидание входа…",
      sign_out: "Выйти",
      back: "Назад",
      sync_tip: "Синхронизировать с Яндекс Музыкой",
      close: "Закрыть",
      like: "Мне нравится",
      dislike: "Не нравится",
      undislike: "Убрать дизлайк",
      disliked_toast: "Трек скрыт из рекомендаций",
      undisliked_toast: "Дизлайк снят",
      add_queue: "В очередь",
      shuffle: "Перемешать",
      prev: "Предыдущий",
      play_pause: "Воспроизвести / Пауза (Space)",
      next: "Следующий",
      repeat: "Повтор",
      mute: "Звук (M)",
      seek_tip: "Кликните для перемотки",
      wave_title: "Моя волна",
      wave_desc: "Бесконечный поток музыки, который подстраивается под ваши лайки и прослушивания.",
      wave_active: "Сейчас играет Моя волна",
      wave_start: "Запустить Мою волну",
      wave_need_login: "Войдите в аккаунт Яндекс, чтобы включить персональную Мою волну.",
      home_personal: "Собрано для вас",
      home_releases: "Новые релизы",
      home_chart: "Чарт Яндекс Музыки",
      empty_title: "Пусто",
      empty_tracks: "Здесь пока нет треков.",
      search_empty_title: "Поиск в Яндекс Музыке",
      search_empty_desc: "Введите название трека, альбома или имя артиста в строку поиска сверху.",
      search_prefix: "Поиск",
      search_artists: "Артисты",
      search_albums: "Альбомы",
      search_playlists: "Плейлисты",
      search_tracks: "Треки",
      gate_likes_title: "Мне нравится",
      gate_likes_desc: "Войдите в Яндекс, чтобы слушать, лайкать и синхронизировать коллекцию треков.",
      gate_dislikes_title: "Дизлайки",
      gate_dislikes_desc: "Войдите в Яндекс, чтобы просматривать скрытые треки и управлять ими.",
      no_dislikes_title: "Нет дизлайков",
      no_dislikes_desc: "Треки, которым вы поставили дизлайк, появятся здесь — в любой момент их можно вернуть обратно.",
      dislikes_banner_desc: "Скрыты из «Моей волны» и рекомендаций. Нажмите на иконку дизлайка, чтобы вернуть трек.",
      gate_playlists_title: "Ваши плейлисты",
      gate_playlists_desc: "Войдите в Яндекс, чтобы открывать созданные и сохранённые плейлисты.",
      no_playlists_title: "Нет плейлистов",
      no_playlists_desc: "Создайте или добавьте плейлисты в Яндекс Музыке — они появятся здесь.",
      album: "Альбом",
      single: "Сингл",
      playlist: "Плейлист",
      tracks_word: "треков",
      albums_word: "альбомов",
      likes_word: "лайков",
      play_all: "Слушать",
      artist: "Артист",
      artist_tab_popular: "Популярное",
      artist_tab_tracks: "Треки",
      artist_tab_albums: "Альбомы",
      artist_tab_similar: "Похожие",
      follow: "Нравится",
      following: "В любимых",
      sign_in_to_like: "Войдите в Яндекс Музыку, чтобы ставить лайки",
      sign_in_to_dislike: "Войдите в Яндекс Музыку, чтобы ставить дизлайки",
      sign_in_to_follow: "Войдите в Яндекс Музыку, чтобы добавлять артистов",
      synced_toast: "Синхронизировано с Яндекс Музыкой",
      load_more: "Загрузить ещё",
      up_next_wave: "Далее в Моей волне",
      track: "Трек",
      track_info: "О треке",
      track_info_tip: "О треке и текст песни",
      lyrics: "Текст песни",
      lyrics_btn: "Текст",
      lyrics_sync: "Синхр.",
      lyrics_empty: "Текст для этого трека пока недоступен в Яндекс Музыке.",
      lyrics_need_login: "Войдите в аккаунт Яндекс, чтобы открывать тексты и караоке-синхронизацию песен.",
      lyrics_loading: "Загрузка текста…",
      lyrics_copy: "Скопировать",
      lyrics_copied: "Текст скопирован",
      lyrics_writers: "Авторы",
      lyrics_source: "Источник",
      meta_album: "Альбом",
      meta_release: "Дата релиза",
      meta_year: "Год",
      meta_genre: "Жанр",
      meta_label: "Лейбл",
      meta_duration: "Длительность",
      meta_position: "Номер в альбоме",
      meta_chart: "Чарт Яндекс Музыки",
      meta_listeners: "слушателей",
      meta_loudness: "Громкость",
      meta_quality: "Поток",
      similar_tracks: "Похожие треки",
      expand_fullscreen: "На весь экран (F)",
      collapse_fullscreen: "Свернуть (Esc)",
      monitor_fullscreen: "На весь экран монитора (F11)",
      now_playing: "Сейчас играет",
      pause: "Пауза",
      of_word: "из",
      choose_artist: "Выберите артиста",
      lyrics_fullscreen_tip: "Текст песни на весь экран (L)",
      wave_by_track: "Волна по треку",
      wave_by_album: "Волна по альбому",
      wave_by_artist: "Волна по артисту",
      wave_started_prefix: "Запущена волна",
      wave_back_personal: "К Моей волне",
      wave_now: "Сейчас в волне",
      wave_in_queue: "в очереди",
      wave_div_default: "Любое",
      wave_div_favorite: "Любимое",
      wave_div_popular: "Популярное",
      wave_div_discover: "Неизвестное",
      wave_div_toast: "Характер волны",
      nav_app: "Приложение",
      nav_settings: "Настройки",
      queue_autoplay_divider: "Автоподбор волны",
      set_sec_playback: "Воспроизведение",
      set_autoplay: "Автоподбор похожих треков",
      set_autoplay_desc: "Когда очередь заканчивается или включён один трек, автоматически подбирать следующие треки, как в Моей волне.",
      set_quality: "Качество звука",
      set_quality_desc: "Предпочтительный битрейт аудиопотока Яндекс Музыки (применяется со следующего трека).",
      set_q_max: "Макс.",
      set_q_high: "320k",
      set_q_med: "192k",
      set_q_low: "128k",
      set_normalize: "Нормализация громкости",
      set_normalize_desc: "Выравнивает громкость тихих и громких треков без искажений.",
      set_seek_step: "Шаг перемотки (← / →)",
      set_seek_step_desc: "На сколько секунд перематывать трек стрелками клавиатуры.",
      set_sec_wave: "Моя волна",
      set_wave_div: "Характер по умолчанию",
      set_wave_div_desc: "Синхронизируется с вашим аккаунтом Яндекс Музыки.",
      set_sec_appearance: "Интерфейс",
      set_theme: "Тема оформления",
      set_theme_desc: "Тёмная или светлая тема плеера и заголовка окна.",
      theme_dark: "Тёмная",
      theme_light: "Светлая",
      set_lang: "Язык интерфейса",
      set_lang_desc: "Переключение между русским и английским языком.",
      set_accent: "Акцентный цвет",
      set_accent_desc: "Основной цвет активных элементов плеера.",
      set_anims: "Плавные анимации",
      set_anims_desc: "Анимации переходов, затухания и полноэкранного режима.",
      set_badge: "Показывать битрейт",
      set_badge_desc: "Отображать бейдж качества (320k / 192k / 30s) рядом с названием трека.",
      set_sec_data: "Аккаунт и данные",
      set_account: "Аккаунт Яндекс",
      set_account_guest: "Вы не вошли в аккаунт",
      set_sync_now: "Синхронизировать",
      set_clear_hist: "Локальная история Onda",
      set_clear_hist_desc: "Очищает локально сохранённый список прослушанных треков на этом ПК.",
      set_clear_hist_btn: "Очистить",
      set_hist_cleared: "Локальная история очищена",
      set_sec_shortcuts: "Горячие клавиши",
      kbd_play: "Пауза / Старт",
      kbd_seek: "Перемотка",
      kbd_skip: "След. / Пред. трек",
      kbd_vol: "Громкость",
      kbd_mute: "Выключить звук",
      kbd_fs: "Полный экран обложки",
      kbd_lyrics: "Полный экран с текстом",
      kbd_winfs: "На весь монитор",
      kbd_search: "Поиск",
      sec_short: "с",
    },
    en: {
      nav_home: "Home",
      nav_wave: "My Vibe",
      nav_search: "Search",
      nav_library: "Library",
      nav_likes: "Liked Tracks",
      nav_dislikes: "Dislikes",
      nav_playlists: "Playlists",
      nav_artists: "Artists",
      nav_albums: "Albums",
      nav_history: "History",
      language: "Language",
      search_placeholder: "Tracks, artists, albums…",
      queue_title: "Queue",
      queue_clear: "Clear",
      queue_cleared: "Queue cleared",
      queue_empty: "Queue is empty",
      play_next: "Play Next",
      more_actions: "More actions",
      copy_link: "Copy Link",
      link_copied: "Link copied",
      add_to_playlist: "Add to Playlist",
      added_to_playlist: "Added to playlist",
      remove_from_playlist: "Remove from Playlist",
      removed_from_playlist: "Removed from playlist",
      create_playlist: "New Playlist",
      create_playlist_placeholder: "Playlist name…",
      create_btn: "Create",
      cancel_btn: "Cancel",
      delete_playlist: "Delete Playlist",
      delete_playlist_confirm: "Delete this playlist from Yandex Music? This cannot be undone.",
      delete_btn: "Delete",
      playlist_created: "Playlist created",
      playlist_deleted: "Playlist deleted",
      go_to_artist: "Go to Artist",
      go_to_album: "Go to Album",
      save_album: "Save Album",
      saved_album: "Saved",
      gate_artists_title: "Favorite Artists",
      gate_artists_desc: "Sign in with Yandex to see artists you follow.",
      no_artists_title: "No favorite artists",
      no_artists_desc: "Like artists and they will appear here.",
      gate_albums_title: "Saved Albums",
      gate_albums_desc: "Sign in with Yandex to browse your saved albums.",
      no_albums_title: "No saved albums",
      no_albums_desc: "Save albums you love and they will show up here.",
      filter_placeholder: "Filter by title or artist…",
      sort_default: "Default order",
      sort_title: "By title",
      sort_artist: "By artist",
      sort_duration: "By duration",
      sleep_timer: "Sleep Timer",
      sleep_off: "Turn off timer",
      sleep_15: "15 minutes",
      sleep_30: "30 minutes",
      sleep_45: "45 minutes",
      sleep_60: "60 minutes",
      sleep_end_track: "End of current track",
      sleep_set_toast: "Sleep timer active",
      sleep_off_toast: "Sleep timer turned off",
      mini_player_tip: "Always-on-top Mini Player (Ctrl+M)",
      mini_expand_tip: "Restore full player (Ctrl+M)",
      wave_lbl_div: "Character",
      wave_lbl_mood: "Mood",
      wave_lbl_lang: "Language",
      wave_mood_all: "Any",
      wave_mood_active: "Energetic",
      wave_mood_fun: "Upbeat",
      wave_mood_calm: "Calm",
      wave_mood_sad: "Melancholic",
      wave_lang_any: "Any",
      wave_lang_russian: "Russian",
      wave_lang_not_russian: "Foreign",
      wave_lang_without_words: "Instrumental",
      set_crossfade: "Track crossfade",
      set_crossfade_desc: "Smoothly blends the end of one track into the next (0s = Gapless).",
      set_off: "Off",
      set_output_dev: "Audio output device",
      set_output_dev_desc: "Choose headphones, speakers, or system default output.",
      set_dev_default: "System default",
      set_restore_sess: "Restore last session",
      set_restore_sess_desc: "Restores your last track, queue, and exact timestamp when Onda starts.",
      set_sec_eq: "5-Band DSP Equalizer",
      set_eq_enable: "Enable equalizer",
      set_eq_desc: "Processed live in real time directly inside the Rust audio stream.",
      eq_flat: "Flat",
      eq_bass: "Bass Boost",
      eq_vocal: "Vocal",
      eq_electronic: "Electronic",
      eq_rock: "Rock",
      eq_acoustic: "Acoustic",
      eq_custom: "Custom",
      set_wave_mood: "Default mood",
      set_wave_lang: "Default language",
      set_sec_windows: "Windows & Discord Integration",
      set_close_tray: "Minimize to system tray on close",
      set_close_tray_desc: "Closing the window hides Onda to the Windows tray while music keeps playing.",
      set_discord_rpc: "Discord Rich Presence",
      set_discord_rpc_desc: "Show current track, artwork, and progress in your Discord status.",
      set_discord_cid: "Custom Discord Client ID (optional)",
      set_discord_cid_desc: "Leave empty to use default ID or supply your own Discord Application ID.",
      kbd_mini: "Mini Player",
      nothing_playing: "Nothing playing",
      pick_track: "Pick a track or start My Vibe",
      sign_in: "Sign in with Yandex",
      login_open: "Sign-in window open",
      waiting_login: "Waiting for sign-in…",
      sign_out: "Sign out",
      back: "Back",
      sync_tip: "Sync with Yandex Music",
      close: "Close",
      like: "Like",
      dislike: "Dislike",
      undislike: "Remove dislike",
      disliked_toast: "Track hidden from recommendations",
      undisliked_toast: "Removed from dislikes",
      add_queue: "Add to queue",
      shuffle: "Shuffle",
      prev: "Previous",
      play_pause: "Play / Pause (Space)",
      next: "Next",
      repeat: "Repeat",
      mute: "Mute (M)",
      seek_tip: "Click to seek",
      wave_title: "My Vibe",
      wave_desc: "An endless personalized stream that adapts to your likes and skips.",
      wave_active: "My Vibe is playing",
      wave_start: "Start My Vibe",
      wave_need_login: "Sign in with your Yandex account to start your personalized My Vibe stream.",
      home_personal: "Made for you",
      home_releases: "New Releases",
      home_chart: "Yandex Music Chart",
      empty_title: "Empty",
      empty_tracks: "No tracks here yet.",
      search_empty_title: "Search Yandex Music",
      search_empty_desc: "Type a track, album, or artist name in the search bar above.",
      search_prefix: "Search",
      search_artists: "Artists",
      search_albums: "Albums",
      search_playlists: "Playlists",
      search_tracks: "Tracks",
      gate_likes_title: "Liked Tracks",
      gate_likes_desc: "Sign in with Yandex to play, like, and sync your track collection.",
      gate_dislikes_title: "Disliked Tracks",
      gate_dislikes_desc: "Sign in with Yandex to view and manage your disliked tracks.",
      no_dislikes_title: "No disliked tracks",
      no_dislikes_desc: "Tracks you dislike will appear here so you can review or restore them anytime.",
      dislikes_banner_desc: "Hidden from My Vibe and recommendations. Click the dislike icon to restore a track.",
      gate_playlists_title: "Your Playlists",
      gate_playlists_desc: "Sign in with Yandex to access your created and saved playlists.",
      no_playlists_title: "No playlists",
      no_playlists_desc: "Create or save playlists in Yandex Music and they will appear here.",
      album: "Album",
      single: "Single",
      playlist: "Playlist",
      tracks_word: "tracks",
      albums_word: "albums",
      likes_word: "likes",
      play_all: "Play",
      artist: "Artist",
      artist_tab_popular: "Popular",
      artist_tab_tracks: "Tracks",
      artist_tab_albums: "Albums",
      artist_tab_similar: "Similar",
      follow: "Like Artist",
      following: "Liked",
      sign_in_to_like: "Sign in to Yandex Music to like tracks",
      sign_in_to_dislike: "Sign in to Yandex Music to dislike tracks",
      sign_in_to_follow: "Sign in to Yandex Music to follow artists",
      synced_toast: "Synced with Yandex Music",
      load_more: "Load more",
      up_next_wave: "Up next on My Vibe",
      track: "Track",
      track_info: "About Track",
      track_info_tip: "Track info & lyrics",
      lyrics: "Lyrics",
      lyrics_btn: "Lyrics",
      lyrics_sync: "Synced",
      lyrics_empty: "Lyrics are not available for this track on Yandex Music yet.",
      lyrics_need_login: "Sign in with your Yandex account to view song lyrics and live sync.",
      lyrics_loading: "Loading lyrics…",
      lyrics_copy: "Copy",
      lyrics_copied: "Lyrics copied",
      lyrics_writers: "Writers",
      lyrics_source: "Source",
      meta_album: "Album",
      meta_release: "Release date",
      meta_year: "Year",
      meta_genre: "Genre",
      meta_label: "Label",
      meta_duration: "Duration",
      meta_position: "Track number",
      meta_chart: "Yandex Chart",
      meta_listeners: "listeners",
      meta_loudness: "Loudness",
      meta_quality: "Stream",
      similar_tracks: "Similar Tracks",
      expand_fullscreen: "Fullscreen (F)",
      collapse_fullscreen: "Collapse (Esc)",
      monitor_fullscreen: "Toggle monitor fullscreen (F11)",
      now_playing: "Now Playing",
      pause: "Pause",
      of_word: "of",
      choose_artist: "Choose artist",
      lyrics_fullscreen_tip: "Fullscreen lyrics (L)",
      wave_by_track: "Track Vibe",
      wave_by_album: "Album Vibe",
      wave_by_artist: "Artist Vibe",
      wave_started_prefix: "Started vibe",
      wave_back_personal: "Back to My Vibe",
      wave_now: "Now in My Vibe",
      wave_in_queue: "queued",
      wave_div_default: "Balanced",
      wave_div_favorite: "Favorites",
      wave_div_popular: "Popular",
      wave_div_discover: "Discover",
      wave_div_toast: "Wave filter",
      nav_app: "App",
      nav_settings: "Settings",
      queue_autoplay_divider: "Autoplay Wave",
      set_sec_playback: "Playback",
      set_autoplay: "Autoplay similar tracks",
      set_autoplay_desc: "When the queue ends or a single track finishes, automatically pick matching tracks like My Vibe.",
      set_quality: "Audio quality",
      set_quality_desc: "Preferred Yandex Music stream quality (applies starting from the next track).",
      set_q_max: "Max",
      set_q_high: "320k",
      set_q_med: "192k",
      set_q_low: "128k",
      set_normalize: "Volume normalization",
      set_normalize_desc: "Balances perceived loudness across quiet and loud tracks without clipping.",
      set_seek_step: "Seek step (← / →)",
      set_seek_step_desc: "Seconds skipped when pressing Left or Right arrow keys.",
      set_sec_wave: "My Vibe",
      set_wave_div: "Default character",
      set_wave_div_desc: "Synced directly with your Yandex Music account.",
      set_sec_appearance: "Appearance",
      set_theme: "Theme",
      set_theme_desc: "Switch between dark and light theme for the player and window titlebar.",
      theme_dark: "Dark",
      theme_light: "Light",
      set_lang: "Interface language",
      set_lang_desc: "Switch between Russian and English.",
      set_accent: "Accent color",
      set_accent_desc: "Primary highlight color used across the player.",
      set_anims: "Smooth animations",
      set_anims_desc: "Enable smooth transitions, fades, and fullscreen motion.",
      set_badge: "Show bitrate badge",
      set_badge_desc: "Show stream quality pill (320k / 192k / 30s) beside the track title.",
      set_sec_data: "Account & Data",
      set_account: "Yandex Account",
      set_account_guest: "Not signed in",
      set_sync_now: "Sync now",
      set_clear_hist: "Local Onda history",
      set_clear_hist_desc: "Clears the locally saved play history stored on this PC.",
      set_clear_hist_btn: "Clear",
      set_hist_cleared: "Local history cleared",
      set_sec_shortcuts: "Keyboard Shortcuts",
      kbd_play: "Play / Pause",
      kbd_seek: "Seek",
      kbd_skip: "Next / Previous",
      kbd_vol: "Volume",
      kbd_mute: "Mute",
      kbd_fs: "Fullscreen cover",
      kbd_lyrics: "Fullscreen lyrics",
      kbd_winfs: "Monitor fullscreen",
      kbd_search: "Search",
      sec_short: "s",
    },
  };

  function t(key) {
    const dict = I18N[state.lang] || I18N.ru;
    return dict[key] || I18N.en[key] || key;
  }

  // --- Rust IPC Bridge ---
  let nextReqId = 1;
  const pending = new Map();

  function ipc(cmd, payload = {}) {
    return new Promise((resolve, reject) => {
      const id = nextReqId++;
      pending.set(id, { resolve, reject });
      window.ipc.postMessage(JSON.stringify({ id, cmd, payload }));
    });
  }

  window.__ondaOnResponse = (id, ok, data) => {
    const entry = pending.get(id);
    if (!entry) return;
    pending.delete(id);
    if (ok) entry.resolve(data);
    else entry.reject(new Error((data && data.error) || "Request failed"));
  };

  let lastPlayedTrackId = null;
  let lastWaveStructSig = "";
  let lastWaveStationSig = "";

  function waveStructSig(p) {
    if (!p) return "";
    return `${!!p.wave_mode}|${p.wave_station || ""}|${p.wave_title || ""}|${p.wave_diversity || "default"}|${p.wave_mood || "all"}|${p.wave_language || "any"}|${p.current_index}|${(p.queue || []).length}|${p.autoplay_start_index}`;
  }

  function waveStationSig(p) {
    if (!p) return "";
    return `${!!p.wave_mode}|${p.wave_station || ""}|${p.wave_title || ""}`;
  }

  window.__ondaOnEvent = (type, data) => {
    if (type === "player_tick" && data) {
      state.player.position_secs = Number(data.position_secs) || 0;
      if (data.duration_secs > 0) state.player.duration_secs = Number(data.duration_secs);
      state.player.sleep_timer_remaining_secs =
        data.sleep_timer_remaining_secs != null ? Number(data.sleep_timer_remaining_secs) : null;
      renderProgressOnly();
      renderSleepBadge();
      updateActiveLyricsHighlight();
      return;
    }
    if (type === "mini_mode" && data) {
      state.miniMode = !!data.enabled;
      document.body.classList.toggle("mini-mode", state.miniMode);
      els.btnMini.classList.toggle("active", state.miniMode);
      if (state.miniMode) {
        closeAllPopovers();
        closeFullscreen();
        renderMiniPlayer();
      }
      return;
    }
    if (type === "player_state") {
      const newTid = data && data.track ? data.track.id : null;
      const trackChanged = newTid && newTid !== lastPlayedTrackId;
      const prevWaveSig = lastWaveStructSig;
      const nextWaveSig = waveStructSig(data);
      const prevStationSig = lastWaveStationSig;
      const nextStationSig = waveStationSig(data);
      const waveStructChanged = nextWaveSig !== prevWaveSig;
      const stationChanged = nextStationSig !== prevStationSig;
      const playStateChanged = !!state.player.is_playing !== !!(data && data.is_playing);
      lastPlayedTrackId = newTid;
      lastWaveStructSig = nextWaveSig;
      lastWaveStationSig = nextStationSig;
      state.player = data;
      renderPlayer();
      syncTrackListPlayingState();
      syncCardPlaybackStates();
      updateTrackDetailPlaybackUI();
      if (state.fullscreen.open) {
        renderFullscreen(trackChanged);
      }
      updateActiveLyricsHighlight();
      if (els.queueDrawer.classList.contains("open") && (trackChanged || waveStructChanged)) {
        renderQueue();
      }
      if (state.view === "wave") {
        if (waveStructChanged) renderWaveView();
        else if (playStateChanged) syncWaveHeroVisualState();
      } else if (state.view === "home") {
        if (stationChanged) refreshHomeWaveSlot();
        else if (waveStructChanged || playStateChanged) syncWaveHeroVisualState();
      }
      if (trackChanged && state.view === "history" && data.track) {
        prependTrackInHistory(data.track);
      }
    } else if (type === "window_fullscreen" && data) {
      state.fullscreen.winFullscreen = !!data.fullscreen;
      syncWinFullscreenIcon();
    } else if (type === "auth_state") {
      const wasAuthed = state.auth.authenticated;
      state.auth = data;
      renderAccount();
      if (wasAuthed !== data.authenticated) {
        state.cache.home = null;
        state.cache.trackDetails.clear();
        state.cache.lyrics.clear();
        if (!data.authenticated) {
          state.likedIds.clear();
          state.dislikedIds.clear();
          state.likedArtistIds.clear();
          state.likedAlbumIds.clear();
          state.ownPlaylists = [];
        }
        if (["home", "wave", "likes", "dislikes", "playlists", "artists", "albums", "history", "settings"].includes(state.view)) {
          loadView(state.view, true);
        } else if (state.view === "track_detail" && state.activeTrackDetail) {
          openTrackDetail(state.activeTrackDetail.trackId, false, true);
        }
        if (state.fullscreen.open && state.fullscreen.showLyrics && state.player.track) {
          loadFullscreenLyrics(state.player.track.id, true);
        }
      }
    } else if (type === "account_sync" && data) {
      applyAccountSync(data);
    } else if (type === "toast" && data && data.message) {
      showToast(data.message, data.kind || "info");
    }
  };

  // --- App State ---
  const state = {
    lang: "ru",
    view: "home",
    viewReqSeq: 0,
    settings: {
      language: "ru",
      wave_diversity: "default",
      wave_mood: "all",
      wave_language: "any",
      autoplay: true,
      audio_quality: "high",
      normalize_volume: false,
      crossfade_secs: 0,
      eq_enabled: false,
      eq_preset: "flat",
      eq_bands: [0, 0, 0, 0, 0],
      output_device: null,
      seek_step_secs: 5,
      accent_color: "gold",
      theme: "dark",
      animations_enabled: true,
      show_bitrate_badge: true,
      close_to_tray: false,
      discord_rpc: true,
      discord_client_id: "",
      restore_session: true,
    },
    miniMode: false,
    audioDevices: [],
    ownPlaylists: [],
    listFilter: { query: "", sort: "default" },
    activeTracksUnfiltered: [],
    activePlaylistDetail: null,
    activeAlbumDetail: null,
    playbackSource: null, // { type: "playlist" | "album", key: string, trackIds: Set<string> }
    navStack: [],
    searchQuery: "",
    activeTracks: [],
    activeAlbums: [],
    activePlaylistArgs: null,
    activeAlbumId: null,
    activeArtist: null, // { data, tracksPage, albumsPage, tab }
    activeTrackDetail: null, // { trackId, data, activeLineIdx }
    fullscreen: {
      open: false,
      showLyrics: false,
      winFullscreen: false,
      lyricsTrackId: null,
      lyrics: null,
      loadingLyrics: false,
      activeLineIdx: -1,
    },
    pagination: null,
    likedIds: new Set(),
    dislikedIds: new Set(),
    likedArtistIds: new Set(),
    likedAlbumIds: new Set(),
    auth: {
      authenticated: false,
      user: null,
      login_open: false,
    },
    player: {
      track: null,
      queue: [],
      current_index: null,
      is_playing: false,
      is_loading: false,
      is_preview: false,
      wave_mode: false,
      wave_station: "user:onyourwave",
      wave_title: null,
      wave_diversity: "default",
      wave_mood: "all",
      wave_language: "any",
      autoplay: true,
      autoplay_start_index: null,
      crossfade_secs: 0,
      sleep_timer_remaining_secs: null,
      sleep_timer_end_of_track: false,
      bitrate_kbps: 0,
      position_secs: 0,
      duration_secs: 0,
      volume: 0.8,
      muted: false,
      shuffle: false,
      repeat_mode: "off",
      error: null,
    },
    lastErrorShown: null,
    cache: {
      home: null,
      trackDetails: new Map(),
      lyrics: new Map(),
    },
  };

  // --- DOM Refs ---
  const els = {
    navItems: [...document.querySelectorAll(".nav-item")],
    themeDark: document.getElementById("theme-dark"),
    themeLight: document.getElementById("theme-light"),
    langRu: document.getElementById("lang-ru"),
    langEn: document.getElementById("lang-en"),
    accountBox: document.getElementById("account-box"),
    backBtn: document.getElementById("back-btn"),
    viewTitle: document.getElementById("view-title"),
    globalSearch: document.getElementById("global-search"),
    refreshBtn: document.getElementById("refresh-btn"),
    content: document.getElementById("content"),
    queueDrawer: document.getElementById("queue-drawer"),
    queueList: document.getElementById("queue-list"),
    queueClear: document.getElementById("queue-clear"),
    queueClose: document.getElementById("queue-close"),
    btnSleep: document.getElementById("btn-sleep"),
    sleepBadge: document.getElementById("sleep-badge"),
    btnQueue: document.getElementById("btn-queue"),
    btnMini: document.getElementById("btn-mini"),
    btnLyrics: document.getElementById("btn-lyrics"),
    npArtWrap: document.getElementById("np-art-wrap"),
    npArt: document.getElementById("np-art"),
    npSpinner: document.getElementById("np-spinner"),
    npTitle: document.getElementById("np-title"),
    npArtist: document.getElementById("np-artist"),
    npBadge: document.getElementById("np-badge"),
    npLike: document.getElementById("np-like"),
    npDislike: document.getElementById("np-dislike"),
    btnShuffle: document.getElementById("btn-shuffle"),
    btnPrev: document.getElementById("btn-prev"),
    btnPlay: document.getElementById("btn-play"),
    icoPlay: document.getElementById("ico-play"),
    icoPause: document.getElementById("ico-pause"),
    btnNext: document.getElementById("btn-next"),
    btnRepeat: document.getElementById("btn-repeat"),
    repeatOneDot: document.getElementById("repeat-one-dot"),
    timeElapsed: document.getElementById("time-elapsed"),
    timeTotal: document.getElementById("time-total"),
    scrubWrap: document.getElementById("scrub-wrap"),
    scrubHover: document.getElementById("scrub-hover"),
    scrubFill: document.getElementById("scrub-fill"),
    scrubThumb: document.getElementById("scrub-thumb"),
    scrubTooltip: document.getElementById("scrub-tooltip"),
    btnMute: document.getElementById("btn-mute"),
    icoVol: document.getElementById("ico-vol"),
    icoMute: document.getElementById("ico-mute"),
    volumeSlider: document.getElementById("volume-slider"),
    fsOverlay: document.getElementById("fs-overlay"),
    fsBg: document.getElementById("fs-bg"),
    fsContext: document.getElementById("fs-context"),
    fsBtnLyrics: document.getElementById("fs-btn-lyrics"),
    fsBtnLyricsLabel: document.getElementById("fs-btn-lyrics-label"),
    fsBtnInfo: document.getElementById("fs-btn-info"),
    fsBtnInfoLabel: document.getElementById("fs-btn-info-label"),
    fsBtnWinfull: document.getElementById("fs-btn-winfull"),
    fsIcoEnter: document.getElementById("fs-ico-enter"),
    fsIcoExit: document.getElementById("fs-ico-exit"),
    fsBtnClose: document.getElementById("fs-btn-close"),
    fsBody: document.getElementById("fs-body"),
    fsCoverWrap: document.getElementById("fs-cover-wrap"),
    fsCover: document.getElementById("fs-cover"),
    fsTitle: document.getElementById("fs-title"),
    fsBadge: document.getElementById("fs-badge"),
    fsArtist: document.getElementById("fs-artist"),
    fsAlbumSep: document.getElementById("fs-album-sep"),
    fsAlbum: document.getElementById("fs-album"),
    fsTimeElapsed: document.getElementById("fs-time-elapsed"),
    fsTimeTotal: document.getElementById("fs-time-total"),
    fsScrubWrap: document.getElementById("fs-scrub-wrap"),
    fsScrubHover: document.getElementById("fs-scrub-hover"),
    fsScrubFill: document.getElementById("fs-scrub-fill"),
    fsScrubThumb: document.getElementById("fs-scrub-thumb"),
    fsScrubTooltip: document.getElementById("fs-scrub-tooltip"),
    fsBtnWave: document.getElementById("fs-btn-wave"),
    fsVolumeRow: document.getElementById("fs-volume-row"),
    fsVolumeSlider: document.getElementById("fs-volume-slider"),
    fsVolumePct: document.getElementById("fs-volume-pct"),
    fsBtnMute: document.getElementById("fs-btn-mute"),
    fsIcoVol: document.getElementById("fs-ico-vol"),
    fsIcoMute: document.getElementById("fs-ico-mute"),
    fsBtnShuffle: document.getElementById("fs-btn-shuffle"),
    fsBtnPrev: document.getElementById("fs-btn-prev"),
    fsBtnPlay: document.getElementById("fs-btn-play"),
    fsIcoPlay: document.getElementById("fs-ico-play"),
    fsIcoPause: document.getElementById("fs-ico-pause"),
    fsBtnNext: document.getElementById("fs-btn-next"),
    fsBtnRepeat: document.getElementById("fs-btn-repeat"),
    fsRepeatOneDot: document.getElementById("fs-repeat-one-dot"),
    fsBtnDislike: document.getElementById("fs-btn-dislike"),
    fsBtnLike: document.getElementById("fs-btn-like"),
    fsLyricsPanel: document.getElementById("fs-lyrics-panel"),
    fsLyricsHeading: document.getElementById("fs-lyrics-heading"),
    fsLyricsSyncBadge: document.getElementById("fs-lyrics-sync-badge"),
    fsLyricsBody: document.getElementById("fs-lyrics-body"),
    miniShell: document.getElementById("mini-shell"),
    miniArt: document.getElementById("mini-art"),
    miniTitle: document.getElementById("mini-title"),
    miniArtist: document.getElementById("mini-artist"),
    miniLike: document.getElementById("mini-like"),
    miniDislike: document.getElementById("mini-dislike"),
    miniExpand: document.getElementById("mini-expand"),
    miniScrubWrap: document.getElementById("mini-scrub-wrap"),
    miniScrubFill: document.getElementById("mini-scrub-fill"),
    miniTimeElapsed: document.getElementById("mini-time-elapsed"),
    miniTimeTotal: document.getElementById("mini-time-total"),
    miniPrev: document.getElementById("mini-prev"),
    miniPlay: document.getElementById("mini-play"),
    miniIcoPlay: document.getElementById("mini-ico-play"),
    miniIcoPause: document.getElementById("mini-ico-pause"),
    miniNext: document.getElementById("mini-next"),
    artistPicker: document.getElementById("artist-picker"),
    trackMenu: document.getElementById("track-menu"),
    sleepMenu: document.getElementById("sleep-menu"),
    modalBackdrop: document.getElementById("modal-backdrop"),
    modalBox: document.getElementById("modal-box"),
    toastRoot: document.getElementById("toast-root"),
  };

  // --- Utilities ---
  const ART_FALLBACK =
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' fill='%2317171b'/%3E%3Cg fill='%233c3c45'%3E%3Crect x='18' y='28' width='3' height='10' rx='1.5'/%3E%3Crect x='24' y='22' width='3' height='22' rx='1.5'/%3E%3Crect x='30' y='17' width='3' height='30' rx='1.5'/%3E%3Crect x='36' y='21' width='3' height='23' rx='1.5'/%3E%3Crect x='42' y='26' width='3' height='13' rx='1.5'/%3E%3C/g%3E%3C/svg%3E";

  function artSrc(url) {
    if (typeof url !== "string") return ART_FALLBACK;
    const trimmed = url.trim();
    if (trimmed.startsWith("https://") || trimmed.startsWith("http://")) return trimmed;
    return ART_FALLBACK;
  }

  function artSrcHd(url) {
    const safe = artSrc(url);
    if (safe === ART_FALLBACK) return ART_FALLBACK;
    return safe.replace(/\/\d+x\d+$/, "/1000x1000");
  }

  function safeHexColor(raw) {
    return typeof raw === "string" && /^#[0-9a-fA-F]{6}$/.test(raw.trim()) ? raw.trim() : null;
  }

  function safeCssUrl(url) {
    return String(url || "").replace(/["\\)\n\r]/g, "");
  }

  function cacheSet(map, key, value, maxSize = 80) {
    if (map.has(key)) map.delete(key);
    map.set(key, value);
    if (map.size > maxSize) {
      const oldest = map.keys().next().value;
      if (oldest !== undefined) map.delete(oldest);
    }
  }

  function shuffleCopy(items) {
    const copy = [...items];
    for (let i = copy.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [copy[i], copy[j]] = [copy[j], copy[i]];
    }
    return copy;
  }

  const GENRE_LABELS = {
    ru: {
      rusrap: "Русский рэп",
      rap: "Рэп и хип-хоп",
      pop: "Поп",
      ruspop: "Русская поп-музыка",
      rock: "Рок",
      rusrock: "Русский рок",
      indie: "Инди",
      electronic: "Электроника",
      electronics: "Электроника",
      dance: "Танцевальная",
      house: "Хаус",
      techno: "Техно",
      alternative: "Альтернатива",
      metal: "Метал",
      rnb: "R&B",
      jazz: "Джаз",
      classical: "Классика",
      soundtrack: "Саундтрек",
      lofi: "Lo-Fi",
      phonk: "Фонк",
      punk: "Панк",
      folk: "Фолк",
      shanson: "Шансон",
      estrada: "Эстрада",
      foreignrap: "Зарубежный рэп",
      local_indie: "Местный инди",
    },
    en: {
      rusrap: "Russian Rap",
      rap: "Rap & Hip-Hop",
      pop: "Pop",
      ruspop: "Russian Pop",
      rock: "Rock",
      rusrock: "Russian Rock",
      indie: "Indie",
      electronic: "Electronic",
      electronics: "Electronic",
      dance: "Dance",
      house: "House",
      techno: "Techno",
      alternative: "Alternative",
      metal: "Metal",
      rnb: "R&B",
      jazz: "Jazz",
      classical: "Classical",
      soundtrack: "Soundtrack",
      lofi: "Lo-Fi",
      phonk: "Phonk",
      punk: "Punk",
      folk: "Folk",
      shanson: "Chanson",
      estrada: "Pop Classics",
      foreignrap: "Hip-Hop / Rap",
    },
  };

  function formatGenre(raw) {
    if (!raw) return "";
    const key = String(raw).toLowerCase();
    const map = GENRE_LABELS[state.lang] || GENRE_LABELS.en;
    if (map[key]) return map[key];
    return raw.charAt(0).toUpperCase() + raw.slice(1);
  }

  function fmtTime(secs) {
    if (!Number.isFinite(secs) || secs < 0) return "0:00";
    const s = Math.floor(secs);
    const m = Math.floor(s / 60);
    const r = s % 60;
    return `${m}:${r < 10 ? "0" : ""}${r}`;
  }

  function fmtCount(n) {
    const num = Number(n) || 0;
    if (num >= 1_000_000) return `${(num / 1_000_000).toFixed(1).replace(/\.0$/, "")}M`;
    if (num >= 1_000) return `${(num / 1_000).toFixed(1).replace(/\.0$/, "")}K`;
    return String(num);
  }

  function esc(str) {
    return String(str || "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function showToast(message, kind = "info") {
    const el = document.createElement("div");
    el.className = `toast ${kind}`;
    el.textContent = message;
    els.toastRoot.appendChild(el);
    setTimeout(() => {
      el.style.opacity = "0";
      el.style.transform = "translateY(6px)";
      el.style.transition = "opacity 0.2s ease, transform 0.2s ease";
      setTimeout(() => el.remove(), 220);
    }, 3200);
  }

  function renderSkeleton() {
    els.content.innerHTML = `<div class="skeleton-list">${Array(8)
      .fill('<div class="skeleton-row"></div>')
      .join("")}</div>`;
  }

  // --- Infinite Scroll Pagination ---
  function clearPagination() {
    state.pagination = null;
    const old = document.getElementById("load-more-footer");
    if (old) old.remove();
  }

  function setupPagination({ cmd, hasMore, nextPage, extraPayload = {}, kind = "tracks", hostEl, targetPageObj = null }) {
    clearPagination();
    if (!hasMore || !hostEl) return;

    state.pagination = {
      cmd,
      hasMore,
      nextPage,
      loading: false,
      extraPayload,
      kind,
      hostEl,
      targetPageObj,
    };
    renderLoadMoreFooter();
    requestAnimationFrame(maybeLoadMoreOnScroll);
  }

  function renderLoadMoreFooter() {
    let footer = document.getElementById("load-more-footer");
    const pg = state.pagination;
    if (!pg || !pg.hasMore) {
      if (footer) footer.remove();
      return;
    }
    if (!footer) {
      footer = document.createElement("div");
      footer.id = "load-more-footer";
      footer.className = "load-more-wrap";
      pg.hostEl.appendChild(footer);
    }
    if (pg.loading) {
      footer.innerHTML = `<div class="load-more-spinner"></div>`;
    } else {
      footer.innerHTML = `<button class="btn-ghost" id="btn-load-more" type="button">${esc(t("load_more"))}</button>`;
      const btn = document.getElementById("btn-load-more");
      if (btn) btn.addEventListener("click", triggerLoadMore);
    }
  }

  async function triggerLoadMore() {
    const pg = state.pagination;
    if (!pg || pg.loading || !pg.hasMore) return;
    pg.loading = true;
    renderLoadMoreFooter();

    try {
      const page = await ipc(pg.cmd, { ...pg.extraPayload, page: pg.nextPage });
      if (state.pagination !== pg) return;

      pg.hasMore = !!page.has_more;
      pg.nextPage = page.next_page || pg.nextPage + 1;
      pg.loading = false;

      if (pg.kind === "tracks") {
        const hasFilterPool = state.activeTracksUnfiltered.length > 0 && pg.hostEl.id === "filtered-track-host";
        const filterActive = hasFilterPool && (Boolean((state.listFilter.query || "").trim()) || state.listFilter.sort !== "default");
        const pool = hasFilterPool ? state.activeTracksUnfiltered : state.activeTracks;
        const existing = new Set(pool.map((tr) => tr.id));
        const fresh = (page.items || []).filter((tr) => !existing.has(tr.id));
        if (hasFilterPool) {
          state.activeTracksUnfiltered.push(...fresh);
        }
        if (filterActive) {
          const entries = filterAndSortTracks(state.activeTracksUnfiltered);
          const tracks = entries.map((e) => e.tr);
          const origMap = entries.map((e) => e.origIndex);
          pg.hostEl.innerHTML = renderTracksHTML(tracks);
          state.activeTracks = tracks;
          bindTrackRows([...pg.hostEl.querySelectorAll(".track-row")], tracks, origMap);
        } else {
          const startIdx = state.activeTracks.length;
          if (!hasFilterPool) {
            state.activeTracks.push(...fresh);
          } else {
            state.activeTracks = state.activeTracksUnfiltered.slice();
          }
          const listEl = pg.hostEl.querySelector(".track-list");
          if (listEl && fresh.length > 0) {
            const frag = document.createElement("div");
            frag.innerHTML = fresh.map((tr, off) => renderSingleTrackRowHTML(tr, startIdx + off)).join("");
            const newRows = [...frag.children];
            newRows.forEach((r) => listEl.appendChild(r));
            bindTrackRows(newRows, state.activeTracks);
          }
        }
        if (pg.targetPageObj) {
          pg.targetPageObj.items = hasFilterPool ? state.activeTracksUnfiltered : state.activeTracks;
          pg.targetPageObj.has_more = pg.hasMore;
          pg.targetPageObj.next_page = pg.nextPage;
        }
      } else if (pg.kind === "albums") {
        const existing = new Set(state.activeAlbums.map((al) => al.id));
        const fresh = (page.items || []).filter((al) => !existing.has(al.id));
        state.activeAlbums.push(...fresh);
        if (pg.targetPageObj) {
          pg.targetPageObj.items = state.activeAlbums;
          pg.targetPageObj.has_more = pg.hasMore;
          pg.targetPageObj.next_page = pg.nextPage;
        }
        const gridEl = pg.hostEl.querySelector(".card-grid");
        if (gridEl && fresh.length > 0) {
          const frag = document.createElement("div");
          frag.innerHTML = fresh.map(renderSingleAlbumCardHTML).join("");
          const newCards = [...frag.children];
          newCards.forEach((c) => gridEl.appendChild(c));
          bindAlbumCardElements(newCards);
        }
      }

      renderLoadMoreFooter();
    } catch (e) {
      if (state.pagination === pg) {
        pg.loading = false;
        renderLoadMoreFooter();
      }
      showToast(e.message, "error");
    }
  }

  function maybeLoadMoreOnScroll() {
    const pg = state.pagination;
    if (!pg || pg.loading || !pg.hasMore) return;
    const dist = els.content.scrollHeight - (els.content.scrollTop + els.content.clientHeight);
    if (dist < 320) triggerLoadMore();
  }

  const ACCENT_THEMES = {
    gold: {
      accent: "#ffcc00",
      hover: "#ffd633",
      soft: "rgba(255, 204, 0, 0.14)",
      ink: "#0c0c0d",
      lightAccent: "#d49400",
      lightHover: "#ba8100",
      lightSoft: "rgba(212, 148, 0, 0.14)",
      lightInk: "#ffffff",
    },
    coral: {
      accent: "#ff5e3a",
      hover: "#ff7859",
      soft: "rgba(255, 94, 58, 0.15)",
      ink: "#0c0c0d",
      lightAccent: "#e24724",
      lightHover: "#c93a1a",
      lightSoft: "rgba(226, 71, 36, 0.12)",
      lightInk: "#ffffff",
    },
    emerald: {
      accent: "#22c55e",
      hover: "#4ade80",
      soft: "rgba(34, 197, 94, 0.15)",
      ink: "#0c0c0d",
      lightAccent: "#16a34a",
      lightHover: "#15803d",
      lightSoft: "rgba(22, 163, 74, 0.12)",
      lightInk: "#ffffff",
    },
    sky: {
      accent: "#38bdf8",
      hover: "#7dd3fc",
      soft: "rgba(56, 189, 248, 0.15)",
      ink: "#0c0c0d",
      lightAccent: "#0284c7",
      lightHover: "#0369a1",
      lightSoft: "rgba(2, 132, 199, 0.12)",
      lightInk: "#ffffff",
    },
    violet: {
      accent: "#a855f7",
      hover: "#c084fc",
      soft: "rgba(168, 85, 247, 0.16)",
      ink: "#ffffff",
      lightAccent: "#9333ea",
      lightHover: "#7e22ce",
      lightSoft: "rgba(147, 51, 234, 0.12)",
      lightInk: "#ffffff",
    },
    mono: {
      accent: "#f3f3f5",
      hover: "#ffffff",
      soft: "rgba(243, 243, 245, 0.13)",
      ink: "#0c0c0d",
      lightAccent: "#18181d",
      lightHover: "#2c2c34",
      lightSoft: "rgba(24, 24, 29, 0.1)",
      lightInk: "#ffffff",
    },
  };

  function applyVisualSettings() {
    const s = state.settings;
    const isLight = s.theme === "light";
    document.body.dataset.theme = isLight ? "light" : "dark";
    els.themeDark.classList.toggle("active", !isLight);
    els.themeLight.classList.toggle("active", isLight);

    const theme = ACCENT_THEMES[s.accent_color] || ACCENT_THEMES.gold;
    const root = document.documentElement.style;
    root.setProperty("--accent", isLight ? theme.lightAccent : theme.accent);
    root.setProperty("--accent-hover", isLight ? theme.lightHover : theme.hover);
    root.setProperty("--accent-soft", isLight ? theme.lightSoft : theme.soft);
    root.setProperty("--accent-ink", isLight ? theme.lightInk : theme.ink);
    document.body.classList.toggle("reduce-motion", !s.animations_enabled);
    renderPlayer();
    if (state.fullscreen.open) renderFullscreen(false);
    if (state.view === "settings") {
      els.content.querySelectorAll("[data-set-theme]").forEach((b) => {
        b.classList.toggle("active", b.dataset.setTheme === (isLight ? "light" : "dark"));
      });
    }
  }

  async function updateSetting(patch) {
    Object.assign(state.settings, patch);
    if (patch.language && patch.language !== state.lang) {
      applyLanguage(patch.language, true);
    }
    applyVisualSettings();
    try {
      const updated = await ipc("update_settings", patch);
      if (updated) {
        state.settings = { ...state.settings, ...updated };
        applyVisualSettings();
      }
    } catch (e) {
      showToast(e.message, "error");
    }
  }

  // --- Language Switch ---
  function applyLanguage(lang, rerender = true) {
    state.lang = lang === "en" ? "en" : "ru";
    document.documentElement.lang = state.lang;
    els.langRu.classList.toggle("active", state.lang === "ru");
    els.langEn.classList.toggle("active", state.lang === "en");
    els.themeDark.title = t("theme_dark");
    els.themeLight.title = t("theme_light");

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });

    els.globalSearch.placeholder = t("search_placeholder");
    els.backBtn.title = t("back");
    els.refreshBtn.title = t("sync_tip");
    els.queueClose.title = t("close");
    els.npLike.title = t("like");
    els.npDislike.title = t("dislike");
    els.btnShuffle.title = t("shuffle");
    els.btnPrev.title = t("prev");
    els.btnPlay.title = t("play_pause");
    els.btnNext.title = t("next");
    els.btnRepeat.title = t("repeat");
    els.btnQueue.title = t("queue_title");
    els.btnSleep.title = t("sleep_timer");
    els.btnMini.title = t("mini_player_tip");
    els.btnLyrics.title = t("lyrics_fullscreen_tip");
    els.miniExpand.title = t("mini_expand_tip");
    els.miniLike.title = t("like");
    els.miniDislike.title = t("dislike");
    els.miniPrev.title = t("prev");
    els.miniPlay.title = t("play_pause");
    els.miniNext.title = t("next");
    els.btnMute.title = t("mute");
    els.fsBtnMute.title = t("mute");
    els.fsBtnWave.title = t("wave_by_track");
    els.scrubWrap.title = t("seek_tip");
    els.npArtWrap.title = state.player.track ? t("expand_fullscreen") : "";
    els.npTitle.title = state.player.track ? t("track_info_tip") : "";

    els.fsBtnLyricsLabel.textContent = t("lyrics_btn");
    els.fsBtnInfoLabel.textContent = t("track_info");
    els.fsBtnLyrics.title = `${t("lyrics")} (L)`;
    els.fsBtnInfo.title = t("track_info");
    els.fsBtnWinfull.title = t("monitor_fullscreen");
    els.fsBtnClose.title = t("collapse_fullscreen");
    els.fsBtnShuffle.title = t("shuffle");
    els.fsBtnPrev.title = t("prev");
    els.fsBtnPlay.title = t("play_pause");
    els.fsBtnNext.title = t("next");
    els.fsBtnRepeat.title = t("repeat");
    els.fsBtnDislike.title = t("dislike");
    els.fsBtnLike.title = t("like");
    els.fsLyricsHeading.textContent = t("lyrics");
    els.fsLyricsSyncBadge.textContent = t("lyrics_sync");

    renderAccount();
    renderPlayer();
    if (els.queueDrawer.classList.contains("open")) renderQueue();
    if (state.fullscreen.open) renderFullscreen(false);

    if (rerender) {
      if (state.view === "artist_profile" && state.activeArtist) renderArtistProfile();
      else if (state.view === "track_detail" && state.activeTrackDetail && state.activeTrackDetail.data) {
        renderTrackDetail();
      } else if (state.view === "playlist_detail" && state.activePlaylistArgs) {
        openPlaylist(state.activePlaylistArgs.owner_uid, state.activePlaylistArgs.kind, false);
      } else if (state.view === "album_detail" && state.activeAlbumId) {
        openAlbum(state.activeAlbumId, false);
      } else {
        loadView(state.view, false);
      }
    }
  }

  // --- Live Two-Way Account Sync & Track Reactions ---
  function prependTrackInHistory(track) {
    const copy = {
      ...track,
      liked: track.liked || state.likedIds.has(track.id),
      disliked: track.disliked || state.dislikedIds.has(track.id),
    };
    const updated = [copy, ...state.activeTracks.filter((tr) => tr.id !== copy.id)];
    const scrollTop = els.content.scrollTop;
    els.content.innerHTML = renderTracksHTML(updated);
    bindTrackListEvents(els.content, updated);
    els.content.scrollTop = scrollTop;
  }

  function applyTrackReactionUI(trackId, { liked, disliked }) {
    if (typeof liked === "boolean") {
      if (liked) state.likedIds.add(trackId);
      else state.likedIds.delete(trackId);
    }
    if (typeof disliked === "boolean") {
      if (disliked) state.dislikedIds.add(trackId);
      else state.dislikedIds.delete(trackId);
    }

    const isLiked = state.likedIds.has(trackId);
    const isDisliked = state.dislikedIds.has(trackId);

    state.activeTracks.forEach((tr) => {
      if (tr.id === trackId) {
        tr.liked = isLiked;
        tr.disliked = isDisliked;
      }
    });

    document.querySelectorAll(".track-row").forEach((row) => {
      if (row.dataset.trackId !== trackId) return;
      row.classList.toggle("is-disliked", isDisliked);
      const lBtn = row.querySelector('[data-action="like"]');
      if (lBtn) lBtn.classList.toggle("liked", isLiked);
      const dBtn = row.querySelector('[data-action="dislike"]');
      if (dBtn) {
        dBtn.classList.toggle("disliked", isDisliked);
        dBtn.title = isDisliked ? t("undislike") : t("dislike");
      }
    });

    if (state.player.track && state.player.track.id === trackId) {
      state.player.track.liked = isLiked;
      state.player.track.disliked = isDisliked;
      els.npLike.classList.toggle("liked", isLiked);
      els.npDislike.classList.toggle("disliked", isDisliked);
      els.npDislike.title = isDisliked ? t("undislike") : t("dislike");
      els.fsBtnLike.classList.toggle("liked", isLiked);
      els.fsBtnDislike.classList.toggle("disliked", isDisliked);
      els.fsBtnDislike.title = isDisliked ? t("undislike") : t("dislike");
      els.miniLike.classList.toggle("liked", isLiked);
      els.miniDislike.classList.toggle("disliked", isDisliked);
    }

    if (state.view === "track_detail" && state.activeTrackDetail && state.activeTrackDetail.data) {
      const tdTr = state.activeTrackDetail.data.track;
      if (tdTr.id === trackId) {
        tdTr.liked = isLiked;
        tdTr.disliked = isDisliked;
        const tdLike = document.getElementById("td-like-btn");
        if (tdLike) tdLike.classList.toggle("liked", isLiked);
        const tdDislike = document.getElementById("td-dislike-btn");
        if (tdDislike) {
          tdDislike.classList.toggle("disliked", isDisliked);
          tdDislike.title = isDisliked ? t("undislike") : t("dislike");
        }
      }
    }
  }

  function toggleTrackLike(track) {
    if (!track) return;
    if (!state.auth.authenticated) {
      showToast(t("sign_in_to_like"), "info");
      return;
    }
    const nextLike = !(track.liked || state.likedIds.has(track.id));
    ipc("toggle_like", { track_id: track.id, album_id: track.album_id, like: nextLike })
      .then((res) => {
        applyTrackReactionUI(track.id, {
          liked: !!res.liked,
          disliked: res.disliked_cleared ? false : undefined,
        });
        if (state.view === "likes" && !res.liked) {
          silentRefreshCloudView("likes");
        } else if (state.view === "dislikes" && res.disliked_cleared) {
          silentRefreshCloudView("dislikes");
        }
      })
      .catch((err) => showToast(err.message, "error"));
  }

  function toggleTrackDislike(track) {
    if (!track) return;
    if (!state.auth.authenticated) {
      showToast(t("sign_in_to_dislike"), "info");
      return;
    }
    const nextDislike = !(track.disliked || state.dislikedIds.has(track.id));
    ipc("toggle_dislike", { track_id: track.id, album_id: track.album_id, dislike: nextDislike })
      .then((res) => {
        applyTrackReactionUI(track.id, {
          disliked: !!res.disliked,
          liked: res.liked_cleared ? false : undefined,
        });
        showToast(res.disliked ? t("disliked_toast") : t("undisliked_toast"), "info");
        if (state.view === "dislikes") {
          silentRefreshCloudView("dislikes");
        } else if (state.view === "likes" && res.liked_cleared) {
          silentRefreshCloudView("likes");
        }
      })
      .catch((err) => showToast(err.message, "error"));
  }

  function applyAccountSync(data) {
    if (Array.isArray(data.liked_ids)) {
      state.likedIds = new Set(data.liked_ids);
      state.activeTracks.forEach((tr) => {
        tr.liked = state.likedIds.has(tr.id);
      });
      document.querySelectorAll(".track-row").forEach((row) => {
        const tid = row.dataset.trackId;
        const btn = row.querySelector('[data-action="like"]');
        if (btn) btn.classList.toggle("liked", state.likedIds.has(tid));
      });
      if (state.player.track) {
        state.player.track.liked = state.likedIds.has(state.player.track.id);
        els.npLike.classList.toggle("liked", !!state.player.track.liked);
        els.fsBtnLike.classList.toggle("liked", !!state.player.track.liked);
      }
      if (state.view === "track_detail" && state.activeTrackDetail && state.activeTrackDetail.data) {
        const tdTr = state.activeTrackDetail.data.track;
        tdTr.liked = state.likedIds.has(tdTr.id);
        const tdLike = document.getElementById("td-like-btn");
        if (tdLike) tdLike.classList.toggle("liked", tdTr.liked);
      }
    }

    if (Array.isArray(data.disliked_ids)) {
      state.dislikedIds = new Set(data.disliked_ids);
      state.activeTracks.forEach((tr) => {
        tr.disliked = state.dislikedIds.has(tr.id);
      });
      document.querySelectorAll(".track-row").forEach((row) => {
        const tid = row.dataset.trackId;
        const isDis = state.dislikedIds.has(tid);
        row.classList.toggle("is-disliked", isDis);
        const btn = row.querySelector('[data-action="dislike"]');
        if (btn) {
          btn.classList.toggle("disliked", isDis);
          btn.title = isDis ? t("undislike") : t("dislike");
        }
      });
      if (state.player.track) {
        const isDis = state.dislikedIds.has(state.player.track.id);
        state.player.track.disliked = isDis;
        els.npDislike.classList.toggle("disliked", isDis);
        els.npDislike.title = isDis ? t("undislike") : t("dislike");
        els.fsBtnDislike.classList.toggle("disliked", isDis);
        els.fsBtnDislike.title = isDis ? t("undislike") : t("dislike");
      }
      if (state.view === "track_detail" && state.activeTrackDetail && state.activeTrackDetail.data) {
        const tdTr = state.activeTrackDetail.data.track;
        tdTr.disliked = state.dislikedIds.has(tdTr.id);
        const tdDislike = document.getElementById("td-dislike-btn");
        if (tdDislike) {
          tdDislike.classList.toggle("disliked", tdTr.disliked);
          tdDislike.title = tdTr.disliked ? t("undislike") : t("dislike");
        }
      }
    }

    if (Array.isArray(data.liked_artist_ids)) {
      state.likedArtistIds = new Set(data.liked_artist_ids);
      if (state.view === "artist_profile" && state.activeArtist) {
        const aid = state.activeArtist.data.artist.id;
        state.activeArtist.data.artist.liked = state.likedArtistIds.has(aid);
        const btn = document.getElementById("artist-follow-btn");
        if (btn) {
          const liked = state.activeArtist.data.artist.liked;
          btn.classList.toggle("following", liked);
          btn.textContent = liked ? t("following") : t("follow");
        }
      }
    }

    if (Array.isArray(data.liked_album_ids)) {
      state.likedAlbumIds = new Set(data.liked_album_ids);
      if (state.view === "album_detail" && state.activeAlbumDetail) {
        const albid = state.activeAlbumDetail.summary.id;
        const saved = state.likedAlbumIds.has(albid);
        state.activeAlbumDetail.summary.liked = saved;
        const btn = document.getElementById("alb-save-btn");
        if (btn) {
          btn.classList.toggle("following", saved);
          btn.textContent = saved ? t("saved_album") : t("save_album");
        }
      }
    }

    if (state.auth.authenticated && ["likes", "dislikes", "playlists", "artists", "albums", "history"].includes(state.view)) {
      silentRefreshCloudView(state.view);
    }
  }

  function renderDislikesBannerHTML(totalCount) {
    return `
      <div class="dislikes-banner">
        <div class="dislikes-banner-left">
          <div class="dislikes-banner-ico" aria-hidden="true">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
              <path d="M10 15v4a3 3 0 0 0 3 3l4-9V2H5.72a2 2 0 0 0-2 1.7l-1.38 9a2 2 0 0 0 2 2.3H10z"></path>
              <path d="M17 2h2.67A2.31 2.31 0 0 1 22 4v7a2.31 2.31 0 0 1-2.33 2H17"></path>
            </svg>
          </div>
          <div class="dislikes-banner-meta">
            <div class="dislikes-banner-title">${esc(t("nav_dislikes"))}</div>
            <div class="dislikes-banner-desc">${esc(t("dislikes_banner_desc"))}</div>
          </div>
        </div>
        <div class="dislikes-count-pill">${totalCount} ${esc(t("tracks_word"))}</div>
      </div>
    `;
  }

  function renderDislikesEmptyHTML() {
    return `
      <div class="empty-state">
        <div class="empty-glyph">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            <path d="M10 15v4a3 3 0 0 0 3 3l4-9V2H5.72a2 2 0 0 0-2 1.7l-1.38 9a2 2 0 0 0 2 2.3H10z"></path>
            <path d="M17 2h2.67A2.31 2.31 0 0 1 22 4v7a2.31 2.31 0 0 1-2.33 2H17"></path>
          </svg>
        </div>
        <div class="empty-title">${esc(t("no_dislikes_title"))}</div>
        <div class="empty-desc">${esc(t("no_dislikes_desc"))}</div>
      </div>
    `;
  }

  async function silentRefreshCloudView(view) {
    if ((state.listFilter.query || "").trim() || state.listFilter.sort !== "default") {
      return;
    }
    const scrollTop = els.content.scrollTop;
    try {
      if (view === "likes") {
        const page = await ipc("get_likes", { page: 0 });
        if (state.view !== "likes") return;
        const freshIds = new Set(page.items.map((tr) => tr.id));
        const tail = state.activeTracks.length > 50
          ? state.activeTracks.filter((tr) => !freshIds.has(tr.id) && state.likedIds.has(tr.id))
          : [];
        const merged = [...page.items, ...tail];
        if (tracksChanged(state.activeTracks, merged)) {
          const prevPg = state.pagination;
          els.content.innerHTML = `${renderFilterToolbarHTML()}<div id="filtered-track-host"></div>`;
          const host = document.getElementById("filtered-track-host");
          bindFilteredTrackList(host, merged);
          setupPagination({
            cmd: "get_likes",
            hasMore: prevPg ? prevPg.hasMore : page.has_more,
            nextPage: prevPg ? prevPg.nextPage : page.next_page,
            kind: "tracks",
            hostEl: host,
          });
          els.content.scrollTop = scrollTop;
        }
      } else if (view === "dislikes") {
        const page = await ipc("get_dislikes", { page: 0 });
        if (state.view !== "dislikes") return;
        const freshIds = new Set(page.items.map((tr) => tr.id));
        const tail = state.activeTracks.length > 50
          ? state.activeTracks.filter((tr) => !freshIds.has(tr.id) && state.dislikedIds.has(tr.id))
          : [];
        const merged = [...page.items, ...tail];
        const total = typeof page.total === "number" ? page.total : merged.length;
        if (tracksChanged(state.activeTracks, merged)) {
          const prevPg = state.pagination;
          if (!merged.length) {
            clearPagination();
            state.activeTracks = [];
            els.content.innerHTML = renderDislikesEmptyHTML();
          } else {
            els.content.innerHTML = `${renderDislikesBannerHTML(total)}${renderFilterToolbarHTML()}<div id="filtered-track-host"></div>`;
            const host = document.getElementById("filtered-track-host");
            bindFilteredTrackList(host, merged);
            setupPagination({
              cmd: "get_dislikes",
              hasMore: prevPg ? prevPg.hasMore : page.has_more,
              nextPage: prevPg ? prevPg.nextPage : page.next_page,
              kind: "tracks",
              hostEl: host,
            });
          }
          els.content.scrollTop = scrollTop;
        }
      } else if (view === "history") {
        const tracks = await ipc("get_history");
        if (state.view !== "history") return;
        if (tracksChanged(state.activeTracks, tracks)) {
          els.content.innerHTML = `${renderFilterToolbarHTML()}<div id="filtered-track-host"></div>`;
          bindFilteredTrackList(document.getElementById("filtered-track-host"), tracks);
          els.content.scrollTop = scrollTop;
        }
      } else if (view === "playlists") {
        const pls = await ipc("get_user_playlists");
        if (state.view !== "playlists" || !pls.length) return;
        els.content.innerHTML = `${renderPlaylistsTopBarHTML()}${renderPlaylistGridHTML(pls)}`;
        bindPlaylistsTopBar();
        bindPlaylistCards(els.content);
        els.content.scrollTop = scrollTop;
      } else if (view === "artists") {
        const artists = await ipc("get_liked_artists");
        if (state.view !== "artists") return;
        els.content.innerHTML = artists.length ? renderArtistGridHTML(artists) : renderEmptyWithTitle(t("no_artists_title"), t("no_artists_desc"));
        bindArtistCards(els.content);
        els.content.scrollTop = scrollTop;
      } else if (view === "albums") {
        const albums = await ipc("get_liked_albums");
        if (state.view !== "albums") return;
        els.content.innerHTML = albums.length ? renderAlbumGridHTML(albums) : renderEmptyWithTitle(t("no_albums_title"), t("no_albums_desc"));
        bindAlbumCards(els.content);
        els.content.scrollTop = scrollTop;
      }
    } catch {
      // Ignore transient poll errors
    }
  }

  function tracksChanged(prev, next) {
    if (!prev || !next || prev.length !== next.length) return true;
    for (let i = 0; i < prev.length; i++) {
      if (
        prev[i].id !== next[i].id ||
        !!prev[i].liked !== !!next[i].liked ||
        !!prev[i].disliked !== !!next[i].disliked
      ) {
        return true;
      }
    }
    return false;
  }

  // --- Navigation History ---
  function pushCurrentRoute() {
    state.navStack.push({
      view: state.view,
      playlistArgs: state.activePlaylistArgs ? { ...state.activePlaylistArgs } : null,
      albumId: state.activeAlbumId,
      artistId: state.activeArtist ? state.activeArtist.data.artist.id : null,
      artistTab: state.activeArtist ? state.activeArtist.tab : "popular",
      trackId: state.activeTrackDetail ? state.activeTrackDetail.trackId : null,
    });
    if (state.navStack.length > 20) state.navStack.shift();
  }

  function navigateBack() {
    const prev = state.navStack.pop();
    if (!prev) {
      loadView("home");
      return;
    }
    if (prev.view === "artist_profile" && prev.artistId) {
      openArtist(prev.artistId, false, prev.artistTab);
    } else if (prev.view === "track_detail" && prev.trackId) {
      openTrackDetail(prev.trackId, false);
    } else if (prev.view === "playlist_detail" && prev.playlistArgs) {
      openPlaylist(prev.playlistArgs.owner_uid, prev.playlistArgs.kind, false);
    } else if (prev.view === "album_detail" && prev.albumId) {
      openAlbum(prev.albumId, false);
    } else {
      loadView(prev.view, false);
    }
  }

  // --- Account ---
  function openYandexLogin() {
    ipc("open_login").catch((e) => showToast(e.message, "error"));
  }

  function renderAccount() {
    const { authenticated, user, login_open } = state.auth;
    if (authenticated && user) {
      els.accountBox.innerHTML = `
        <div class="user-pill">
          <img class="user-avatar" src="${esc(artSrc(user.avatar_url))}" alt="" />
          <div class="user-info">
            <div class="user-name">${esc(user.display_name)}</div>
            <div class="user-sub">
              <span>${state.lang === "en" ? "Yandex" : "Яндекс"}</span>
              ${user.has_plus ? `<span class="plus-pill">PLUS</span>` : ""}
            </div>
          </div>
          <button id="btn-logout" class="icon-btn sm" title="${esc(t("sign_out"))}">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
              <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"></path>
              <polyline points="16 17 21 12 16 7"></polyline>
              <line x1="21" y1="12" x2="9" y2="12"></line>
            </svg>
          </button>
        </div>
      `;
      document.getElementById("btn-logout").addEventListener("click", () => {
        ipc("logout").catch((err) => showToast(err.message, "error"));
      });
    } else {
      els.accountBox.innerHTML = `
        <button id="btn-sidebar-login" class="login-btn">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            <path d="M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4"></path>
            <polyline points="10 17 15 12 10 7"></polyline>
            <line x1="15" y1="12" x2="3" y2="12"></line>
          </svg>
          <span>${esc(login_open ? t("login_open") : t("sign_in"))}</span>
        </button>
        ${
          login_open
            ? `<div class="login-waiting"><span class="pulse-dot"></span><span>${esc(t("waiting_login"))}</span></div>`
            : ""
        }
      `;
      document.getElementById("btn-sidebar-login").addEventListener("click", openYandexLogin);
    }
  }

  function renderAuthGate(title, desc) {
    els.content.innerHTML = `
      <div class="empty-state">
        <div class="empty-glyph">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            <path d="M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4"></path>
            <polyline points="10 17 15 12 10 7"></polyline>
            <line x1="15" y1="12" x2="3" y2="12"></line>
          </svg>
        </div>
        <div class="empty-title">${esc(title)}</div>
        <div class="empty-desc">${esc(desc)}</div>
        <button id="gate-login-btn" class="login-btn primary">
          <span>${esc(t("sign_in"))}</span>
        </button>
      </div>
    `;
    document.getElementById("gate-login-btn").addEventListener("click", openYandexLogin);
  }

  function animateContentIn() {
    els.content.classList.remove("view-enter");
    void els.content.offsetWidth;
    els.content.classList.add("view-enter");
  }

  // --- Track, Artist, Album & Playlist Components ---
  function renderSingleTrackRowHTML(tr, i, opts = {}) {
    const curId = state.player.track ? state.player.track.id : null;
    const paused = !state.player.is_playing;
    const isCurrent = curId === tr.id;
    const isLiked = tr.liked || state.likedIds.has(tr.id);
    const isDisliked = tr.disliked || state.dislikedIds.has(tr.id);
    tr.liked = isLiked;
    tr.disliked = isDisliked;
    const displayNum = opts.displayNum != null ? opts.displayNum : i + 1;
    const idxCell = isCurrent
      ? `<span class="eq-bars ${paused ? "paused" : ""}"><span></span><span></span><span></span></span>`
      : `${displayNum}`;
    const explicit = tr.content_warning === "explicit" ? `<span class="badge-explicit">E</span>` : "";
    const artistHtml =
      (tr.artists && tr.artists.length > 0) || tr.artist_id
        ? `<span class="artist-link" data-artist-id="${tr.artist_id || 0}">${esc(tr.artist)}</span>`
        : `<span>${esc(tr.artist)}</span>`;
    const albumHtml =
      tr.album_id && tr.album_title
        ? `<span class="sep-dot">·</span><span class="album-link" data-album-id="${tr.album_id}">${esc(tr.album_title)}</span>`
        : "";
    const extraCls = opts.extraClass ? ` ${opts.extraClass}` : "";
    const dislikedRowCls = isDisliked ? " is-disliked" : "";
    const inDislikesCls = state.view === "dislikes" ? " in-dislikes-view" : "";
    const extraStyle = opts.extraStyle ? ` style="${opts.extraStyle}"` : "";
    const qIdxAttr = opts.waveQueueIdx != null ? ` data-wave-qidx="${opts.waveQueueIdx}"` : "";

    return `
      <div class="track-row ${isCurrent ? "playing" : ""}${dislikedRowCls}${inDislikesCls}${extraCls}" data-idx="${i}" data-display-num="${displayNum}" data-track-id="${esc(tr.id)}"${qIdxAttr}${extraStyle}>
        <div class="track-idx">${idxCell}</div>
        <img class="track-thumb" src="${esc(artSrc(tr.artwork_url))}" loading="lazy" alt="" />
        <div class="track-info">
          <div class="track-title-line">
            <span class="track-title track-title-link" title="${esc(t("track_info_tip"))}">${esc(tr.title)}</span>
            ${explicit}
          </div>
          <div class="track-sub-line">${artistHtml}${albumHtml}</div>
        </div>
        <button class="icon-btn sm row-action" data-action="wave" data-idx="${i}" title="${esc(t("wave_by_track"))}">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            <circle cx="12" cy="12" r="2.6"></circle>
            <path d="M16.24 7.76a6 6 0 0 1 0 8.48"></path>
            <path d="M7.76 16.24a6 6 0 0 1 0-8.48"></path>
            <path d="M19.07 4.93a10 10 0 0 1 0 14.14"></path>
            <path d="M4.93 19.07a10 10 0 0 1 0-14.14"></path>
          </svg>
        </button>
        <button class="icon-btn sm row-action like-btn ${isLiked ? "liked" : ""}" data-action="like" data-idx="${i}" title="${esc(t("like"))}">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            <path d="M12 20.4l-1.3-1.2C5.4 14.5 2.5 11.8 2.5 8.4 2.5 5.6 4.7 3.5 7.4 3.5c1.6 0 3.1.8 4.6 2.1 1.5-1.3 3-2.1 4.6-2.1 2.7 0 4.9 2.1 4.9 4.9 0 3.4-2.9 6.1-8.2 10.8L12 20.4z"></path>
          </svg>
        </button>
        <button class="icon-btn sm row-action dislike-btn ${isDisliked ? "disliked" : ""}" data-action="dislike" data-idx="${i}" title="${esc(isDisliked ? t("undislike") : t("dislike"))}">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            <path d="M10 15v4a3 3 0 0 0 3 3l4-9V2H5.72a2 2 0 0 0-2 1.7l-1.38 9a2 2 0 0 0 2 2.3H10z"></path>
            <path d="M17 2h2.67A2.31 2.31 0 0 1 22 4v7a2.31 2.31 0 0 1-2.33 2H17"></path>
          </svg>
        </button>
        <button class="icon-btn sm row-action" data-action="more" data-idx="${i}" title="${esc(t("more_actions"))}">
          <svg viewBox="0 0 24 24" fill="currentColor">
            <circle cx="5" cy="12" r="1.8"></circle>
            <circle cx="12" cy="12" r="1.8"></circle>
            <circle cx="19" cy="12" r="1.8"></circle>
          </svg>
        </button>
        <div class="track-dur">${fmtTime(tr.duration_ms / 1000)}</div>
      </div>
    `;
  }

  function renderTracksHTML(tracks) {
    if (!tracks || tracks.length === 0) {
      return `
        <div class="empty-state">
          <div class="empty-title">${esc(t("empty_title"))}</div>
          <div class="empty-desc">${esc(t("empty_tracks"))}</div>
        </div>
      `;
    }
    return `<div class="track-list">${tracks.map((tr, i) => renderSingleTrackRowHTML(tr, i)).join("")}</div>`;
  }

  // --- Multi-Artist Picker, Track Context Menu, Sleep Menu & Modals ---
  function closeArtistPicker() {
    els.artistPicker.classList.add("hidden");
    els.artistPicker.innerHTML = "";
  }

  function closeTrackMenu() {
    els.trackMenu.classList.add("hidden");
    els.trackMenu.innerHTML = "";
  }

  function closeSleepMenu() {
    els.sleepMenu.classList.add("hidden");
    els.sleepMenu.innerHTML = "";
  }

  function closeAllPopovers() {
    closeArtistPicker();
    closeTrackMenu();
    closeSleepMenu();
  }

  function closeModal() {
    els.modalBackdrop.classList.add("hidden");
    els.modalBox.innerHTML = "";
  }

  function positionFloatingMenu(menuEl, x, y) {
    menuEl.classList.remove("hidden");
    menuEl.style.left = "0px";
    menuEl.style.top = "0px";
    const rect = menuEl.getBoundingClientRect();
    const margin = 10;
    const left = Math.max(margin, Math.min(x, window.innerWidth - rect.width - margin));
    const top = Math.max(margin, Math.min(y, window.innerHeight - rect.height - margin));
    menuEl.style.left = `${Math.round(left)}px`;
    menuEl.style.top = `${Math.round(top)}px`;
  }

  function renderEmptyWithTitle(title, desc) {
    return `
      <div class="empty-state">
        <div class="empty-title">${esc(title)}</div>
        <div class="empty-desc">${esc(desc)}</div>
      </div>`;
  }

  function openCreatePlaylistModal(onCreated = null) {
    closeAllPopovers();
    els.modalBox.innerHTML = `
      <div class="modal-title">${esc(t("create_playlist"))}</div>
      <input id="modal-pl-name" class="modal-input" type="text" placeholder="${esc(t("create_playlist_placeholder"))}" maxlength="80" autocomplete="off" />
      <div class="modal-actions">
        <button id="modal-cancel" class="btn-ghost" type="button">${esc(t("cancel_btn"))}</button>
        <button id="modal-confirm" class="btn-primary" type="button">${esc(t("create_btn"))}</button>
      </div>
    `;
    els.modalBackdrop.classList.remove("hidden");
    const inp = document.getElementById("modal-pl-name");
    setTimeout(() => inp.focus(), 30);

    const submit = async () => {
      const title = inp.value.trim();
      if (!title) return;
      try {
        const created = await ipc("create_playlist", { title });
        state.ownPlaylists = [created, ...state.ownPlaylists.filter((p) => p.kind !== created.kind)];
        closeModal();
        showToast(`${t("playlist_created")}: ${created.title}`, "success");
        if (onCreated) onCreated(created);
      } catch (e) {
        showToast(e.message, "error");
      }
    };

    document.getElementById("modal-cancel").addEventListener("click", closeModal);
    document.getElementById("modal-confirm").addEventListener("click", submit);
    inp.addEventListener("keydown", (e) => {
      if (e.key === "Enter") submit();
      else if (e.key === "Escape") closeModal();
    });
  }

  function openDeletePlaylistModal(kind, title) {
    closeAllPopovers();
    els.modalBox.innerHTML = `
      <div class="modal-title">${esc(t("delete_playlist"))}: ${esc(title)}</div>
      <div class="modal-desc">${esc(t("delete_playlist_confirm"))}</div>
      <div class="modal-actions">
        <button id="modal-cancel" class="btn-ghost" type="button">${esc(t("cancel_btn"))}</button>
        <button id="modal-confirm-del" class="btn-danger" type="button">${esc(t("delete_btn"))}</button>
      </div>
    `;
    els.modalBackdrop.classList.remove("hidden");
    document.getElementById("modal-cancel").addEventListener("click", closeModal);
    document.getElementById("modal-confirm-del").addEventListener("click", async () => {
      try {
        await ipc("delete_playlist", { kind });
        state.ownPlaylists = state.ownPlaylists.filter((p) => p.kind !== kind);
        closeModal();
        showToast(t("playlist_deleted"), "success");
        loadView("playlists", true);
      } catch (e) {
        showToast(e.message, "error");
      }
    });
  }

  async function openTrackContextMenu(track, x, y, opts = {}) {
    if (!track) return;
    closeAllPopovers();
    const isLiked = !!(track.liked || state.likedIds.has(track.id));
    const isDisliked = !!(track.disliked || state.dislikedIds.has(track.id));
    const isPlayingThis = !!(state.player.track && state.player.track.id === track.id && state.player.is_playing);
    const inEditablePlaylist =
      state.view === "playlist_detail" &&
      state.activePlaylistDetail &&
      state.activePlaylistDetail.summary &&
      state.activePlaylistDetail.summary.editable &&
      typeof opts.origIndex === "number";

    const renderMenu = (playlists) => {
      const plItemsHtml = state.auth.authenticated
        ? `
          <div class="ctx-sep"></div>
          <div class="ctx-sub-label">${esc(t("add_to_playlist"))}</div>
          ${(playlists || [])
            .slice(0, 8)
            .map(
              (pl) => `
            <button class="ctx-item" data-ctx="add_pl" data-pl-kind="${pl.kind}" type="button">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><line x1="12" y1="5" x2="12" y2="19"></line><line x1="5" y1="12" x2="19" y2="12"></line></svg>
              <span>${esc(pl.title)}</span>
            </button>`
            )
            .join("")}
          <button class="ctx-item" data-ctx="new_pl_add" type="button">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="12" r="9"></circle><line x1="12" y1="8" x2="12" y2="16"></line><line x1="8" y1="12" x2="16" y2="12"></line></svg>
            <span>${esc(t("create_playlist"))}…</span>
          </button>`
        : "";

      els.trackMenu.innerHTML = `
        <div class="ctx-head">
          <div class="ctx-head-title">${esc(track.title)}</div>
          <div class="ctx-head-sub">${esc(track.artist)}</div>
        </div>
        <button class="ctx-item" data-ctx="play" type="button">
          <svg viewBox="0 0 24 24" fill="currentColor"><polygon points="8 5 19 12 8 19 8 5"></polygon></svg>
          <span>${esc(isPlayingThis ? t("pause") : t("play_all"))}</span>
        </button>
        <button class="ctx-item" data-ctx="play_next" type="button">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><polygon points="5 4 13 10 5 16 5 4"></polygon><line x1="17" y1="5" x2="17" y2="19"></line></svg>
          <span>${esc(t("play_next"))}</span>
        </button>
        <button class="ctx-item" data-ctx="add_queue" type="button">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><line x1="4" y1="7" x2="20" y2="7"></line><line x1="4" y1="12" x2="20" y2="12"></line><line x1="4" y1="17" x2="13" y2="17"></line><line x1="18" y1="14" x2="18" y2="20"></line><line x1="15" y1="17" x2="21" y2="17"></line></svg>
          <span>${esc(t("add_queue"))}</span>
        </button>
        <button class="ctx-item" data-ctx="wave" type="button">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="12" r="2.6"></circle><path d="M16.24 7.76a6 6 0 0 1 0 8.48"></path><path d="M7.76 16.24a6 6 0 0 1 0-8.48"></path></svg>
          <span>${esc(t("wave_by_track"))}</span>
        </button>
        <div class="ctx-sep"></div>
        <button class="ctx-item ${isLiked ? "active" : ""}" data-ctx="like" type="button">
          <svg viewBox="0 0 24 24" fill="${isLiked ? "currentColor" : "none"}" stroke="currentColor" stroke-width="1.8"><path d="M12 20.4l-1.3-1.2C5.4 14.5 2.5 11.8 2.5 8.4 2.5 5.6 4.7 3.5 7.4 3.5c1.6 0 3.1.8 4.6 2.1 1.5-1.3 3-2.1 4.6-2.1 2.7 0 4.9 2.1 4.9 4.9 0 3.4-2.9 6.1-8.2 10.8L12 20.4z"></path></svg>
          <span>${esc(t("like"))}</span>
        </button>
        <button class="ctx-item ${isDisliked ? "danger" : ""}" data-ctx="dislike" type="button">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M10 15v4a3 3 0 0 0 3 3l4-9V2H5.72a2 2 0 0 0-2 1.7l-1.38 9a2 2 0 0 0 2 2.3H10z"></path><path d="M17 2h2.67A2.31 2.31 0 0 1 22 4v7a2.31 2.31 0 0 1-2.33 2H17"></path></svg>
          <span>${esc(isDisliked ? t("undislike") : t("dislike"))}</span>
        </button>
        <div class="ctx-sep"></div>
        ${
          (track.artists && track.artists.length) || track.artist_id
            ? `<button class="ctx-item" data-ctx="artist" type="button">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2"></path><circle cx="12" cy="7" r="4"></circle></svg>
                <span>${esc(t("go_to_artist"))}</span>
              </button>`
            : ""
        }
        ${
          track.album_id
            ? `<button class="ctx-item" data-ctx="album" type="button">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="9"></circle><circle cx="12" cy="12" r="2.5"></circle></svg>
                <span>${esc(t("go_to_album"))}</span>
              </button>`
            : ""
        }
        <button class="ctx-item" data-ctx="info" type="button">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="9"></circle><line x1="12" y1="16" x2="12" y2="12"></line><line x1="12" y1="8" x2="12.01" y2="8"></line></svg>
          <span>${esc(t("track_info_tip"))}</span>
        </button>
        <button class="ctx-item" data-ctx="copy_link" type="button">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"></path><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"></path></svg>
          <span>${esc(t("copy_link"))}</span>
        </button>
        ${plItemsHtml}
        ${
          inEditablePlaylist
            ? `<div class="ctx-sep"></div>
               <button class="ctx-item danger" data-ctx="remove_pl" type="button">
                 <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><polyline points="3 6 5 6 21 6"></polyline><path d="M19 6l-1 14H6L5 6"></path></svg>
                 <span>${esc(t("remove_from_playlist"))}</span>
               </button>`
            : ""
        }
      `;

      positionFloatingMenu(els.trackMenu, x, y);

      els.trackMenu.querySelectorAll("[data-ctx]").forEach((btn) => {
        btn.addEventListener("click", async (ev) => {
          ev.stopPropagation();
          const act = btn.dataset.ctx;
          const anchor = opts.anchorEl || btn;
          closeTrackMenu();

          if (act === "play") {
            if (state.player.track && state.player.track.id === track.id) ipc("toggle_play");
            else if (opts.tracks && typeof opts.idx === "number") {
              if (state.view === "playlist_detail" && state.activePlaylistArgs) {
                const fullList = state.activeTracksUnfiltered.length ? state.activeTracksUnfiltered : opts.tracks;
                setPlaybackSource(
                  "playlist",
                  `${state.activePlaylistArgs.owner_uid}:${state.activePlaylistArgs.kind}`,
                  fullList
                );
              } else if (state.view === "album_detail" && state.activeAlbumId != null) {
                setPlaybackSource("album", String(state.activeAlbumId), opts.tracks);
              } else {
                state.playbackSource = null;
              }
              ipc("play_queue", { tracks: opts.tracks, index: opts.idx });
            } else {
              state.playbackSource = null;
              ipc("play_queue", { tracks: [track], index: 0 });
            }
          } else if (act === "play_next") {
            ipc("play_next", track).catch((e) => showToast(e.message, "error"));
          } else if (act === "add_queue") {
            ipc("add_to_queue", track).catch((e) => showToast(e.message, "error"));
          } else if (act === "wave") {
            startWaveStation(`track:${track.id}`, track.title);
          } else if (act === "like") {
            toggleTrackLike(track);
          } else if (act === "dislike") {
            toggleTrackDislike(track);
          } else if (act === "artist") {
            openArtistOrPicker(track, anchor);
          } else if (act === "album" && track.album_id) {
            openAlbum(track.album_id, true);
          } else if (act === "info") {
            openTrackDetail(track, true);
          } else if (act === "copy_link") {
            const url = track.album_id
              ? `https://music.yandex.ru/album/${track.album_id}/track/${track.id}`
              : `https://music.yandex.ru/track/${track.id}`;
            copyTextToClipboard(url).then(() => showToast(t("link_copied"), "success"));
          } else if (act === "add_pl") {
            const kind = Number(btn.dataset.plKind);
            try {
              await ipc("add_track_to_playlist", { kind, track_id: track.id, album_id: track.album_id });
              showToast(t("added_to_playlist"), "success");
            } catch (e) {
              showToast(e.message, "error");
            }
          } else if (act === "new_pl_add") {
            openCreatePlaylistModal(async (created) => {
              try {
                await ipc("add_track_to_playlist", { kind: created.kind, track_id: track.id, album_id: track.album_id });
                showToast(`${t("added_to_playlist")}: ${created.title}`, "success");
              } catch (e) {
                showToast(e.message, "error");
              }
            });
          } else if (act === "remove_pl" && inEditablePlaylist) {
            const sum = state.activePlaylistDetail.summary;
            try {
              await ipc("remove_track_from_playlist", {
                kind: sum.kind,
                index: opts.origIndex,
                track_id: track.id,
                album_id: track.album_id,
              });
              showToast(t("removed_from_playlist"), "info");
              openPlaylist(sum.owner_uid, sum.kind, false);
            } catch (e) {
              showToast(e.message, "error");
            }
          }
        });
      });
    };

    renderMenu(state.ownPlaylists);
    if (state.auth.authenticated && state.ownPlaylists.length === 0) {
      ipc("get_own_playlists")
        .then((pls) => {
          state.ownPlaylists = pls || [];
          if (!els.trackMenu.classList.contains("hidden")) {
            renderMenu(state.ownPlaylists);
          }
        })
        .catch(() => {});
    }
  }

  function renderSleepBadge() {
    const p = state.player;
    const active = p.sleep_timer_end_of_track || (p.sleep_timer_remaining_secs != null && p.sleep_timer_remaining_secs > 0);
    els.btnSleep.classList.toggle("active", active);
    if (p.sleep_timer_end_of_track) {
      els.sleepBadge.textContent = "♪1";
      els.sleepBadge.classList.remove("hidden");
    } else if (p.sleep_timer_remaining_secs != null && p.sleep_timer_remaining_secs > 0) {
      els.sleepBadge.textContent = fmtTime(p.sleep_timer_remaining_secs);
      els.sleepBadge.classList.remove("hidden");
    } else {
      els.sleepBadge.classList.add("hidden");
    }
  }

  function openSleepTimerMenu(anchorEl) {
    const wasOpen = !els.sleepMenu.classList.contains("hidden");
    closeAllPopovers();
    if (wasOpen) return;

    const p = state.player;
    const items = [
      { key: "off", label: t("sleep_off"), payload: { minutes: null, end_of_track: false }, active: !p.sleep_timer_end_of_track && !p.sleep_timer_remaining_secs },
      { key: "15", label: t("sleep_15"), payload: { minutes: 15, end_of_track: false }, active: false },
      { key: "30", label: t("sleep_30"), payload: { minutes: 30, end_of_track: false }, active: false },
      { key: "45", label: t("sleep_45"), payload: { minutes: 45, end_of_track: false }, active: false },
      { key: "60", label: t("sleep_60"), payload: { minutes: 60, end_of_track: false }, active: false },
      { key: "eot", label: t("sleep_end_track"), payload: { minutes: null, end_of_track: true }, active: !!p.sleep_timer_end_of_track },
    ];

    els.sleepMenu.innerHTML = `
      <div class="ctx-sub-label">${esc(t("sleep_timer"))}</div>
      ${items
        .map(
          (it) => `<button class="ctx-item ${it.active ? "active" : ""}" data-sleep-key="${it.key}" type="button">${esc(it.label)}</button>`
        )
        .join("")}
    `;

    const rect = anchorEl.getBoundingClientRect();
    positionFloatingMenu(els.sleepMenu, rect.left - 80, rect.top - 220);

    els.sleepMenu.querySelectorAll("[data-sleep-key]").forEach((btn) => {
      btn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        const found = items.find((i) => i.key === btn.dataset.sleepKey);
        closeSleepMenu();
        if (!found) return;
        ipc("set_sleep_timer", found.payload)
          .then(() => {
            showToast(found.key === "off" ? t("sleep_off_toast") : `${t("sleep_set_toast")}: ${found.label}`, "info");
          })
          .catch((e) => showToast(e.message, "error"));
      });
    });
  }

  function filterAndSortTracks(rawTracks) {
    const q = (state.listFilter.query || "").trim().toLowerCase();
    let list = rawTracks.map((tr, origIndex) => ({ tr, origIndex }));
    if (q) {
      list = list.filter(({ tr }) =>
        (tr.title && tr.title.toLowerCase().includes(q)) ||
        (tr.artist && tr.artist.toLowerCase().includes(q)) ||
        (tr.album_title && tr.album_title.toLowerCase().includes(q))
      );
    }
    const sort = state.listFilter.sort || "default";
    if (sort === "title") {
      list.sort((a, b) => (a.tr.title || "").localeCompare(b.tr.title || ""));
    } else if (sort === "artist") {
      list.sort((a, b) => (a.tr.artist || "").localeCompare(b.tr.artist || ""));
    } else if (sort === "duration") {
      list.sort((a, b) => (b.tr.duration_ms || 0) - (a.tr.duration_ms || 0));
    }
    return list;
  }

  function renderFilterToolbarHTML(extraRightHtml = "") {
    return `
      <div class="list-toolbar">
        <div class="filter-shell">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="11" cy="11" r="7.5"></circle><line x1="20" y1="20" x2="16.4" y2="16.4"></line></svg>
          <input id="list-filter-input" class="filter-input" type="text" placeholder="${esc(t("filter_placeholder"))}" value="${esc(state.listFilter.query)}" autocomplete="off" spellcheck="false" />
        </div>
        <div style="display:flex;align-items:center;gap:8px">
          <select id="list-sort-select" class="sort-select" aria-label="Sort">
            <option value="default" ${state.listFilter.sort === "default" ? "selected" : ""}>${esc(t("sort_default"))}</option>
            <option value="title" ${state.listFilter.sort === "title" ? "selected" : ""}>${esc(t("sort_title"))}</option>
            <option value="artist" ${state.listFilter.sort === "artist" ? "selected" : ""}>${esc(t("sort_artist"))}</option>
            <option value="duration" ${state.listFilter.sort === "duration" ? "selected" : ""}>${esc(t("sort_duration"))}</option>
          </select>
          ${extraRightHtml}
        </div>
      </div>
    `;
  }

  function bindFilteredTrackList(listHostEl, rawTracks) {
    state.activeTracksUnfiltered = rawTracks;
    const rebuild = () => {
      const entries = filterAndSortTracks(state.activeTracksUnfiltered);
      const tracks = entries.map((e) => e.tr);
      const origMap = entries.map((e) => e.origIndex);
      listHostEl.innerHTML = renderTracksHTML(tracks);
      state.activeTracks = tracks;
      bindTrackRows([...listHostEl.querySelectorAll(".track-row")], tracks, origMap);
      if (state.pagination && state.pagination.hostEl === listHostEl) {
        renderLoadMoreFooter();
      }
    };
    rebuild();

    const inp = document.getElementById("list-filter-input");
    if (inp) {
      inp.addEventListener("input", () => {
        state.listFilter.query = inp.value;
        rebuild();
      });
    }
    const sel = document.getElementById("list-sort-select");
    if (sel) {
      sel.addEventListener("change", () => {
        state.listFilter.sort = sel.value;
        rebuild();
      });
    }
  }

  function renderPlaylistsTopBarHTML() {
    return `
      <div class="list-toolbar" style="justify-content:flex-end">
        <button id="btn-create-playlist" class="btn-primary" type="button">+ ${esc(t("create_playlist"))}</button>
      </div>
    `;
  }

  function bindPlaylistsTopBar() {
    const btn = document.getElementById("btn-create-playlist");
    if (btn) {
      btn.addEventListener("click", () => {
        openCreatePlaylistModal(() => loadView("playlists", true));
      });
    }
  }

  function showArtistPicker(artists, anchorEl, onBeforeNavigate = null) {
    if (!artists || !artists.length) return;
    if (artists.length === 1) {
      closeArtistPicker();
      if (onBeforeNavigate) onBeforeNavigate();
      openArtist(artists[0].id, true);
      return;
    }

    els.artistPicker.innerHTML = `
      <div class="artist-picker-head">${esc(t("choose_artist"))}</div>
      ${artists
        .map(
          (a) => `
        <button class="artist-picker-item" data-pick-artist-id="${a.id}" type="button">
          <span class="artist-picker-name">${esc(a.name)}</span>
          <svg class="artist-picker-arrow" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <polyline points="9 18 15 12 9 6"></polyline>
          </svg>
        </button>`
        )
        .join("")}
    `;

    els.artistPicker.classList.remove("hidden");
    els.artistPicker.style.left = "0px";
    els.artistPicker.style.top = "0px";

    const anchorRect = anchorEl.getBoundingClientRect();
    const popRect = els.artistPicker.getBoundingClientRect();
    const margin = 12;

    let left = anchorRect.left;
    if (left + popRect.width > window.innerWidth - margin) {
      left = Math.max(margin, window.innerWidth - popRect.width - margin);
    }
    left = Math.max(margin, left);

    let top = anchorRect.bottom + 8;
    if (top + popRect.height > window.innerHeight - margin) {
      top = Math.max(margin, anchorRect.top - popRect.height - 8);
    }

    els.artistPicker.style.left = `${Math.round(left)}px`;
    els.artistPicker.style.top = `${Math.round(top)}px`;

    els.artistPicker.querySelectorAll(".artist-picker-item").forEach((btn) => {
      btn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        const aid = Number(btn.dataset.pickArtistId);
        closeArtistPicker();
        if (aid > 0) {
          if (onBeforeNavigate) onBeforeNavigate();
          openArtist(aid, true);
        }
      });
    });
  }

  async function openArtistOrPicker(entity, anchorEl, onBeforeNavigate = null) {
    if (!entity) return;
    const rawList = Array.isArray(entity.artists) ? entity.artists : [];
    const seen = new Set();
    const unique = [];
    for (const a of rawList) {
      if (a && a.id > 0 && !seen.has(a.id)) {
        seen.add(a.id);
        unique.push({ id: a.id, name: a.name || String(a.id) });
      }
    }

    if (unique.length > 1) {
      showArtistPicker(unique, anchorEl, onBeforeNavigate);
      return;
    }
    if (unique.length === 1) {
      closeArtistPicker();
      if (onBeforeNavigate) onBeforeNavigate();
      openArtist(unique[0].id, true);
      return;
    }

    // Fallback for older cached local history entries lacking `artists[]`
    if (entity.id && typeof entity.id === "string" && entity.artist && entity.artist.includes(",")) {
      try {
        const cached = state.cache.trackDetails.get(entity.id);
        const detail = cached || (await ipc("get_track_detail", { track_id: entity.id }));
        if (detail && Array.isArray(detail.artists) && detail.artists.length > 0) {
          cacheSet(state.cache.trackDetails, entity.id, detail);
          entity.artists = detail.artists.map((a) => ({ id: a.id, name: a.name }));
          showArtistPicker(entity.artists, anchorEl, onBeforeNavigate);
          return;
        }
      } catch {
        // fall through to artist_id
      }
    }

    if (entity.artist_id > 0) {
      closeArtistPicker();
      if (onBeforeNavigate) onBeforeNavigate();
      openArtist(entity.artist_id, true);
    }
  }

  function bindTrackRows(rows, tracks, origIndexMap = null) {
    rows.forEach((row) => {
      row.addEventListener("contextmenu", (e) => {
        const idx = Number(row.dataset.idx);
        const track = tracks[idx];
        if (!track) return;
        e.preventDefault();
        const origIndex = origIndexMap ? origIndexMap[idx] : idx;
        openTrackContextMenu(track, e.clientX, e.clientY, { tracks, idx, origIndex, anchorEl: row });
      });

      row.addEventListener("click", (e) => {
        const idx = Number(row.dataset.idx);
        const track = tracks[idx];
        if (!track) return;

        const artistEl = e.target.closest(".artist-link");
        if (artistEl) {
          e.stopPropagation();
          openArtistOrPicker(track, artistEl);
          return;
        }
        const albumEl = e.target.closest(".album-link");
        if (albumEl) {
          const albid = Number(albumEl.dataset.albumId);
          if (albid > 0) {
            e.stopPropagation();
            openAlbum(albid, true);
            return;
          }
        }

        const titleEl = e.target.closest(".track-title-link");
        if (titleEl) {
          e.stopPropagation();
          openTrackDetail(track, true);
          return;
        }

        const btn = e.target.closest("button[data-action]");
        if (btn) {
          e.stopPropagation();
          const action = btn.dataset.action;
          if (action === "wave") {
            startWaveStation(`track:${track.id}`, track.title);
          } else if (action === "like") {
            toggleTrackLike(track);
          } else if (action === "dislike") {
            toggleTrackDislike(track);
          } else if (action === "more") {
            const rect = btn.getBoundingClientRect();
            const origIndex = origIndexMap ? origIndexMap[idx] : idx;
            openTrackContextMenu(track, rect.right - 220, rect.bottom + 6, {
              tracks,
              idx,
              origIndex,
              anchorEl: btn,
            });
          }
          return;
        }

        const waveQidxAttr = row.dataset.waveQidx;
        if (waveQidxAttr !== undefined && state.player.wave_mode) {
          const widx = Number(waveQidxAttr);
          if (state.player.current_index === widx) {
            ipc("toggle_play");
          } else {
            ipc("play_index", { index: widx }).catch((err) => showToast(err.message, "error"));
          }
          return;
        }

        if (state.player.track && state.player.track.id === track.id) {
          ipc("toggle_play");
        } else {
          if (state.view === "playlist_detail" && state.activePlaylistArgs) {
            const fullList = state.activeTracksUnfiltered.length ? state.activeTracksUnfiltered : tracks;
            setPlaybackSource(
              "playlist",
              `${state.activePlaylistArgs.owner_uid}:${state.activePlaylistArgs.kind}`,
              fullList
            );
          } else if (state.view === "album_detail" && state.activeAlbumId != null) {
            setPlaybackSource("album", String(state.activeAlbumId), tracks);
          } else {
            state.playbackSource = null;
          }
          ipc("play_queue", { tracks, index: idx }).catch((err) =>
            showToast(err.message, "error")
          );
        }
      });
    });
  }

  function bindTrackListEvents(container, tracks) {
    state.activeTracks = tracks;
    bindTrackRows([...container.querySelectorAll(".track-row")], tracks);
  }

  function syncTrackListPlayingState() {
    const curId = state.player.track ? state.player.track.id : null;
    const paused = !state.player.is_playing;
    document.querySelectorAll(".track-row").forEach((row) => {
      const tid = row.dataset.trackId;
      const isPlaying = curId === tid;
      row.classList.toggle("playing", isPlaying);
      const idxEl = row.querySelector(".track-idx");
      if (idxEl) {
        const existingEq = idxEl.querySelector(".eq-bars");
        if (isPlaying) {
          if (existingEq) {
            existingEq.classList.toggle("paused", paused);
          } else {
            idxEl.innerHTML = `<span class="eq-bars ${paused ? "paused" : ""}"><span></span><span></span><span></span></span>`;
          }
        } else if (existingEq) {
          const num = row.dataset.displayNum || String(Number(row.dataset.idx) + 1);
          idxEl.textContent = num;
        }
      }
      if (state.player.track && state.player.track.id === tid) {
        const likeBtn = row.querySelector('[data-action="like"]');
        if (likeBtn) likeBtn.classList.toggle("liked", !!state.player.track.liked);
        const dislikeBtn = row.querySelector('[data-action="dislike"]');
        if (dislikeBtn) {
          const isDis = !!(state.player.track.disliked || state.dislikedIds.has(tid));
          dislikeBtn.classList.toggle("disliked", isDis);
          row.classList.toggle("is-disliked", isDis);
        }
      }
    });
  }

  function renderArtistGridHTML(artists) {
    return `<div class="artist-grid">${artists
      .map(
        (a) => `
        <button class="artist-card" data-artist-id="${a.id}">
          <img class="artist-card-avatar" src="${esc(artSrc(a.avatar_url))}" loading="lazy" alt="" />
          <div class="artist-card-name">${esc(a.name)}</div>
          ${a.likes_count ? `<div class="artist-card-sub">${fmtCount(a.likes_count)} ${esc(t("likes_word"))}</div>` : ""}
        </button>
      `
      )
      .join("")}</div>`;
  }

  function bindArtistCards(container) {
    container.querySelectorAll(".artist-card").forEach((card) => {
      card.addEventListener("click", () => {
        const aid = Number(card.dataset.artistId);
        if (aid > 0) openArtist(aid, true);
      });
    });
  }

  const CARD_PLAY_SVG = `<svg viewBox="0 0 24 24" fill="currentColor"><polygon points="8 5 19 12 8 19 8 5"></polygon></svg>`;
  const CARD_PAUSE_SVG = `<svg viewBox="0 0 24 24" fill="currentColor"><rect x="6.5" y="5" width="3.8" height="14" rx="1"></rect><rect x="13.7" y="5" width="3.8" height="14" rx="1"></rect></svg>`;

  function setPlaybackSource(type, key, tracks) {
    if (!type || !key || !Array.isArray(tracks) || !tracks.length) {
      state.playbackSource = null;
      return;
    }
    state.playbackSource = {
      type,
      key: String(key),
      trackIds: new Set(tracks.map((tr) => tr.id)),
      pendingUntil: Date.now() + 3000,
    };
  }

  function isCardSourceActive(type, key) {
    if (state.player.wave_mode || !state.player.track) return false;
    const src = state.playbackSource;
    if (!src || src.type !== type || src.key !== String(key)) return false;
    return src.trackIds.has(state.player.track.id);
  }

  function syncCardPlaybackStates() {
    const playingNow = !!state.player.is_playing;
    if (state.playbackSource) {
      const matched =
        !state.player.wave_mode &&
        !!state.player.track &&
        state.playbackSource.trackIds.has(state.player.track.id);
      if (matched) {
        state.playbackSource.pendingUntil = 0;
      } else if (!state.playbackSource.pendingUntil || Date.now() > state.playbackSource.pendingUntil) {
        state.playbackSource = null;
      }
    }

    document.querySelectorAll(".album-card").forEach((card) => {
      const key = card.dataset.albumId;
      const active = isCardSourceActive("album", key);
      const isPlaying = active && playingNow;
      card.classList.toggle("is-active-source", active);
      card.classList.toggle("is-playing", isPlaying);
      const badge = card.querySelector("[data-card-play]");
      if (badge && !badge.classList.contains("loading")) {
        badge.classList.toggle("active", active);
        badge.classList.toggle("playing", isPlaying);
        badge.innerHTML = isPlaying ? CARD_PAUSE_SVG : CARD_PLAY_SVG;
        badge.title = isPlaying ? t("pause") : t("play_all");
      }
    });

    document.querySelectorAll(".playlist-card").forEach((card) => {
      const key = `${card.dataset.ownerUid}:${card.dataset.kind}`;
      const active = isCardSourceActive("playlist", key);
      const isPlaying = active && playingNow;
      card.classList.toggle("is-active-source", active);
      card.classList.toggle("is-playing", isPlaying);
      const badge = card.querySelector("[data-card-play]");
      if (badge && !badge.classList.contains("loading")) {
        badge.classList.toggle("active", active);
        badge.classList.toggle("playing", isPlaying);
        badge.innerHTML = isPlaying ? CARD_PAUSE_SVG : CARD_PLAY_SVG;
        badge.title = isPlaying ? t("pause") : t("play_all");
      }
    });

    const plBtn = document.getElementById("pl-play-all");
    if (plBtn && state.activePlaylistArgs) {
      const key = `${state.activePlaylistArgs.owner_uid}:${state.activePlaylistArgs.kind}`;
      const isPlaying = isCardSourceActive("playlist", key) && playingNow;
      plBtn.textContent = isPlaying ? t("pause") : t("play_all");
    }
    const albBtn = document.getElementById("alb-play-all");
    if (albBtn && state.activeAlbumId != null) {
      const isPlaying = isCardSourceActive("album", String(state.activeAlbumId)) && playingNow;
      albBtn.textContent = isPlaying ? t("pause") : t("play_all");
    }
  }

  function renderSingleAlbumCardHTML(al) {
    const subParts = [];
    if (al.year) subParts.push(String(al.year));
    if (al.artist) subParts.push(al.artist);
    const active = isCardSourceActive("album", String(al.id));
    const isPlaying = active && !!state.player.is_playing;
    return `
      <div class="pl-card album-card ${active ? "is-active-source" : ""} ${isPlaying ? "is-playing" : ""}" data-album-id="${al.id}" role="button" tabindex="0">
        <div class="pl-cover-wrap">
          <img class="pl-cover" src="${esc(artSrc(al.artwork_url))}" loading="lazy" alt="" />
          <div class="pl-play-badge ${active ? "active" : ""} ${isPlaying ? "playing" : ""}" data-card-play="1" role="button" title="${esc(isPlaying ? t("pause") : t("play_all"))}">
            ${isPlaying ? CARD_PAUSE_SVG : CARD_PLAY_SVG}
          </div>
        </div>
        <div class="pl-title">${esc(al.title)}</div>
        <div class="pl-sub">${esc(subParts.join(" · "))}</div>
      </div>
    `;
  }

  function renderAlbumGridHTML(albums) {
    return `<div class="card-grid">${albums.map(renderSingleAlbumCardHTML).join("")}</div>`;
  }

  async function playAlbumImmediately(albumId, badgeEl) {
    if (!albumId || badgeEl.classList.contains("loading")) return;
    if (isCardSourceActive("album", String(albumId))) {
      ipc("toggle_play").catch((e) => showToast(e.message, "error"));
      return;
    }
    const prevSource = state.playbackSource;
    badgeEl.classList.add("loading");
    try {
      const detail = await ipc("get_album_detail", { album_id: albumId });
      const tracks = detail && detail.tracks ? detail.tracks : [];
      if (!tracks.length) {
        showToast(t("empty_tracks"), "info");
        return;
      }
      setPlaybackSource("album", String(albumId), tracks);
      await ipc("play_queue", { tracks, index: 0 });
    } catch (e) {
      state.playbackSource = prevSource;
      showToast(e.message, "error");
    } finally {
      badgeEl.classList.remove("loading");
      syncCardPlaybackStates();
    }
  }

  function bindAlbumCardElements(cards) {
    cards.forEach((card) => {
      card.addEventListener("click", (e) => {
        const id = Number(card.dataset.albumId);
        if (id <= 0) return;
        const playBtn = e.target.closest("[data-card-play]");
        if (playBtn) {
          e.stopPropagation();
          playAlbumImmediately(id, playBtn);
          return;
        }
        openAlbum(id, true);
      });
      card.addEventListener("keydown", (e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          const id = Number(card.dataset.albumId);
          if (id > 0) openAlbum(id, true);
        }
      });
    });
  }

  function bindAlbumCards(container) {
    bindAlbumCardElements([...container.querySelectorAll(".album-card")]);
  }

  function renderPlaylistGridHTML(playlists) {
    return `<div class="card-grid">${playlists
      .map((pl) => {
        const key = `${pl.owner_uid}:${pl.kind}`;
        const active = isCardSourceActive("playlist", key);
        const isPlaying = active && !!state.player.is_playing;
        return `
        <div class="pl-card playlist-card ${active ? "is-active-source" : ""} ${isPlaying ? "is-playing" : ""}" data-owner-uid="${pl.owner_uid}" data-kind="${pl.kind}" role="button" tabindex="0">
          <div class="pl-cover-wrap">
            <img class="pl-cover" src="${esc(artSrc(pl.artwork_url))}" loading="lazy" alt="" />
            <div class="pl-play-badge ${active ? "active" : ""} ${isPlaying ? "playing" : ""}" data-card-play="1" role="button" title="${esc(isPlaying ? t("pause") : t("play_all"))}">
              ${isPlaying ? CARD_PAUSE_SVG : CARD_PLAY_SVG}
            </div>
          </div>
          <div class="pl-title">${esc(pl.title)}</div>
          <div class="pl-sub">${esc(pl.owner_name)}${pl.track_count ? ` · ${pl.track_count}` : ""}</div>
        </div>
      `;
      })
      .join("")}</div>`;
  }

  async function playPlaylistImmediately(ownerUid, kind, badgeEl) {
    if (badgeEl.classList.contains("loading")) return;
    const key = `${ownerUid}:${kind}`;
    if (isCardSourceActive("playlist", key)) {
      ipc("toggle_play").catch((e) => showToast(e.message, "error"));
      return;
    }
    const prevSource = state.playbackSource;
    badgeEl.classList.add("loading");
    try {
      const detail = await ipc("get_playlist_detail", { owner_uid: ownerUid, kind });
      const tracks = detail && detail.tracks ? detail.tracks : [];
      if (!tracks.length) {
        showToast(t("empty_tracks"), "info");
        return;
      }
      setPlaybackSource("playlist", key, tracks);
      await ipc("play_queue", { tracks, index: 0 });
    } catch (e) {
      state.playbackSource = prevSource;
      showToast(e.message, "error");
    } finally {
      badgeEl.classList.remove("loading");
      syncCardPlaybackStates();
    }
  }

  function bindPlaylistCards(container) {
    container.querySelectorAll(".playlist-card").forEach((card) => {
      card.addEventListener("click", (e) => {
        const ownerUid = Number(card.dataset.ownerUid);
        const kind = Number(card.dataset.kind);
        const playBtn = e.target.closest("[data-card-play]");
        if (playBtn) {
          e.stopPropagation();
          playPlaylistImmediately(ownerUid, kind, playBtn);
          return;
        }
        openPlaylist(ownerUid, kind, true);
      });
      card.addEventListener("keydown", (e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          openPlaylist(Number(card.dataset.ownerUid), Number(card.dataset.kind), true);
        }
      });
    });
  }

  // --- Views ---
  function viewTitleFor(view) {
    const map = {
      home: "nav_home",
      wave: "nav_wave",
      search: "nav_search",
      likes: "nav_likes",
      dislikes: "nav_dislikes",
      playlists: "nav_playlists",
      artists: "nav_artists",
      albums: "nav_albums",
      history: "nav_history",
      settings: "nav_settings",
    };
    return map[view] ? t(map[view]) : "Onda";
  }

  function setNavActive(view) {
    els.navItems.forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.view === view);
    });
  }

  async function startWaveStation(station, title = null) {
    if (!state.auth.authenticated) {
      showToast(t("wave_need_login"), "info");
      openYandexLogin();
      return;
    }
    try {
      state.playbackSource = null;
      await ipc("start_wave", { station, title });
      syncCardPlaybackStates();
      const label = title ? `${t("wave_started_prefix")}: ${title}` : t("wave_active");
      showToast(label, "success");
    } catch (e) {
      showToast(e.message, "error");
    }
  }

  async function startOrToggleWave() {
    if (!state.auth.authenticated) {
      showToast(t("wave_need_login"), "info");
      openYandexLogin();
      return;
    }
    if (state.player.wave_mode && state.player.track) {
      ipc("toggle_play");
      return;
    }
    await startWaveStation("user:onyourwave", null);
  }

  async function setWaveSettings(patch) {
    if (!state.auth.authenticated) {
      showToast(t("wave_need_login"), "info");
      openYandexLogin();
      return;
    }
    try {
      const res = await ipc("set_wave_settings", patch);
      if (res.diversity) {
        state.player.wave_diversity = res.diversity;
        state.settings.wave_diversity = res.diversity;
      }
      if (res.mood_energy) {
        state.player.wave_mood = res.mood_energy;
        state.settings.wave_mood = res.mood_energy;
      }
      if (res.language) {
        state.player.wave_language = res.language;
        state.settings.wave_language = res.language;
      }
      showToast(t("wave_div_toast"), "success");
      syncWaveHeroVisualState();
      if (state.view === "settings") renderSettingsView();
    } catch (e) {
      showToast(e.message, "error");
    }
  }

  function renderWaveLinesSVG(uid) {
    return `
      <svg class="wave-lines-svg" viewBox="0 0 1200 320" preserveAspectRatio="none" aria-hidden="true">
        <defs>
          <linearGradient id="wg1-${uid}" x1="0%" y1="0%" x2="100%" y2="0%">
            <stop offset="0%" stop-color="#ffcc00" stop-opacity="0" />
            <stop offset="28%" stop-color="#ffcc00" stop-opacity="0.58" />
            <stop offset="68%" stop-color="#ff6b2b" stop-opacity="0.46" />
            <stop offset="100%" stop-color="#c837ab" stop-opacity="0" />
          </linearGradient>
          <linearGradient id="wg2-${uid}" x1="0%" y1="0%" x2="100%" y2="0%">
            <stop offset="0%" stop-color="#ff8c2b" stop-opacity="0" />
            <stop offset="35%" stop-color="#ffe066" stop-opacity="0.42" />
            <stop offset="72%" stop-color="#ff4d6d" stop-opacity="0.34" />
            <stop offset="100%" stop-color="#9d4edd" stop-opacity="0" />
          </linearGradient>
        </defs>
        <path class="wave-path p1" stroke="url(#wg1-${uid})" d="M -80 185 C 160 80, 390 280, 650 155 C 900 45, 1080 235, 1280 140" />
        <path class="wave-path p2" stroke="url(#wg2-${uid})" d="M -80 130 C 210 245, 470 55, 740 185 C 980 290, 1120 95, 1280 175" />
        <path class="wave-path p3" stroke="url(#wg1-${uid})" d="M -80 235 C 240 165, 510 270, 790 130 C 1020 35, 1140 195, 1280 110" />
        <path class="wave-path p4" stroke="url(#wg2-${uid})" d="M -80 85 C 190 150, 440 20, 700 120 C 930 215, 1110 135, 1280 220" />
      </svg>
    `;
  }

  function renderWaveSettingsBarHTML() {
    const curDiv = state.player.wave_diversity || state.settings.wave_diversity || "default";
    const curMood = state.player.wave_mood || state.settings.wave_mood || "all";
    const curLang = state.player.wave_language || state.settings.wave_language || "any";

    const divItems = [
      { id: "default", label: t("wave_div_default"), ico: `<circle cx="12" cy="12" r="3"></circle><path d="M19.4 15a8 8 0 0 0 0-6"></path><path d="M4.6 9a8 8 0 0 0 0 6"></path>` },
      { id: "favorite", label: t("wave_div_favorite"), ico: `<path d="M12 20.4l-1.3-1.2C5.4 14.5 2.5 11.8 2.5 8.4 2.5 5.6 4.7 3.5 7.4 3.5c1.6 0 3.1.8 4.6 2.1 1.5-1.3 3-2.1 4.6-2.1 2.7 0 4.9 2.1 4.9 4.9 0 3.4-2.9 6.1-8.2 10.8L12 20.4z"></path>` },
      { id: "popular", label: t("wave_div_popular"), ico: `<polygon points="12 2 15.1 8.3 22 9.3 17 14.1 18.2 21 12 17.8 5.8 21 7 14.1 2 9.3 8.9 8.3 12 2"></polygon>` },
      { id: "discover", label: t("wave_div_discover"), ico: `<circle cx="12" cy="12" r="9"></circle><polygon points="15.8 8.2 13.8 13.8 8.2 15.8 10.2 10.2 15.8 8.2"></polygon>` },
    ];
    const divRow = `
      <div class="wave-filter-row">
        <span class="wave-filter-lbl">${esc(t("wave_lbl_div"))}</span>
        ${divItems
          .map(
            (it) => `
          <button class="wave-chip ${curDiv === it.id ? "active" : ""}" data-wave-div="${it.id}" type="button">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">${it.ico}</svg>
            <span>${esc(it.label)}</span>
          </button>`
          )
          .join("")}
      </div>
    `;

    const moodItems = [
      ["all", t("wave_mood_all")],
      ["active", t("wave_mood_active")],
      ["fun", t("wave_mood_fun")],
      ["calm", t("wave_mood_calm")],
      ["sad", t("wave_mood_sad")],
    ];
    const langItems = [
      ["any", t("wave_lang_any")],
      ["russian", t("wave_lang_russian")],
      ["not-russian", t("wave_lang_not_russian")],
      ["without-words", t("wave_lang_without_words")],
    ];

    return `
      <div class="wave-settings-grid">
        ${divRow}
        <div class="wave-filter-row">
          <span class="wave-filter-lbl">${esc(t("wave_lbl_mood"))}</span>
          ${moodItems
            .map(
              ([id, lbl]) =>
                `<button class="wave-chip ${curMood === id ? "active" : ""}" data-wave-mood="${id}" type="button"><span>${esc(lbl)}</span></button>`
            )
            .join("")}
        </div>
        <div class="wave-filter-row">
          <span class="wave-filter-lbl">${esc(t("wave_lbl_lang"))}</span>
          ${langItems
            .map(
              ([id, lbl]) =>
                `<button class="wave-chip ${curLang === id ? "active" : ""}" data-wave-lang="${id}" type="button"><span>${esc(lbl)}</span></button>`
            )
            .join("")}
        </div>
      </div>
    `;
  }

  function renderWaveHeroHTML({ large, orbId }) {
    const p = state.player;
    const wavePlaying = p.wave_mode && p.is_playing;
    const isCustomStation = p.wave_mode && p.wave_station && p.wave_station !== "user:onyourwave";
    const heading = isCustomStation && p.wave_title
      ? p.wave_title
      : wavePlaying
        ? t("wave_active")
        : t("wave_title");
    const stationLabel = isCustomStation
      ? p.wave_station.startsWith("album:")
        ? t("wave_by_album")
        : p.wave_station.startsWith("artist:")
          ? t("wave_by_artist")
          : t("wave_by_track")
      : "";
    const orbSvg = wavePlaying
      ? `<svg viewBox="0 0 24 24" fill="currentColor"><rect x="6.5" y="5" width="3.8" height="14" rx="1"></rect><rect x="13.7" y="5" width="3.8" height="14" rx="1"></rect></svg>`
      : `<svg viewBox="0 0 24 24" fill="currentColor"><polygon points="8 5 19 12 8 19 8 5"></polygon></svg>`;

    const orbHtml = `
      <div class="wave-orb-wrap ${wavePlaying ? "pulsing" : ""}">
        <span class="wave-orb-ring r1"></span>
        <span class="wave-orb-ring r2"></span>
        <button id="${orbId}" class="wave-orb ${wavePlaying ? "pulsing" : ""}" title="${esc(t("wave_start"))}">
          ${orbSvg}
        </button>
      </div>
    `;

    const customBadge = isCustomStation
      ? `<div class="wave-station-pill"><span>${esc(stationLabel)}</span></div>`
      : "";
    const backPersonalBtn = isCustomStation
      ? `<div class="wave-settings-bar"><button id="wave-back-personal" class="wave-chip" type="button">${esc(t("wave_back_personal"))}</button></div>`
      : renderWaveSettingsBarHTML();

    if (large) {
      return `
        <div class="wave-hero large ${wavePlaying ? "is-playing" : ""}" id="active-wave-hero">
          <div class="wave-mesh"></div>
          ${renderWaveLinesSVG("lg")}
          ${orbHtml}
          <div class="wave-hero-content">
            ${customBadge}
            <div class="wave-text">
              <h2>${esc(heading)}</h2>
              <p>${esc(t("wave_desc"))}</p>
            </div>
            ${backPersonalBtn}
          </div>
        </div>
      `;
    }

    return `
      <div class="wave-hero ${wavePlaying ? "is-playing" : ""}" id="active-wave-hero">
        <div class="wave-mesh"></div>
        ${renderWaveLinesSVG("sm")}
        <div class="wave-hero-content">
          ${customBadge}
          <div class="wave-text">
            <h2>${esc(heading)}</h2>
            <p>${esc(t("wave_desc"))}</p>
          </div>
          ${backPersonalBtn}
        </div>
        ${orbHtml}
      </div>
    `;
  }

  function bindWaveHeroEvents(container, orbId) {
    const orb = document.getElementById(orbId);
    if (orb) orb.addEventListener("click", startOrToggleWave);
    container.querySelectorAll("[data-wave-div]").forEach((btn) => {
      btn.addEventListener("click", () => setWaveSettings({ diversity: btn.dataset.waveDiv }));
    });
    container.querySelectorAll("[data-wave-mood]").forEach((btn) => {
      btn.addEventListener("click", () => setWaveSettings({ mood_energy: btn.dataset.waveMood }));
    });
    container.querySelectorAll("[data-wave-lang]").forEach((btn) => {
      btn.addEventListener("click", () => setWaveSettings({ language: btn.dataset.waveLang }));
    });
    const backBtn = document.getElementById("wave-back-personal");
    if (backBtn) {
      backBtn.addEventListener("click", () => startWaveStation("user:onyourwave", null));
    }
  }

  function refreshHomeWaveSlot() {
    const slot = document.getElementById("home-wave-slot");
    if (!slot) return;
    slot.innerHTML = renderWaveHeroHTML({ large: false, orbId: "home-wave-btn" });
    bindWaveHeroEvents(slot, "home-wave-btn");
  }

  function syncWaveHeroVisualState() {
    const hero = document.getElementById("active-wave-hero");
    if (!hero) return;
    const wavePlaying = state.player.wave_mode && state.player.is_playing;
    hero.classList.toggle("is-playing", wavePlaying);
    const wrap = hero.querySelector(".wave-orb-wrap");
    if (wrap) wrap.classList.toggle("pulsing", wavePlaying);
    const orb = hero.querySelector(".wave-orb");
    if (orb) {
      orb.classList.toggle("pulsing", wavePlaying);
      orb.innerHTML = wavePlaying
        ? `<svg viewBox="0 0 24 24" fill="currentColor"><rect x="6.5" y="5" width="3.8" height="14" rx="1"></rect><rect x="13.7" y="5" width="3.8" height="14" rx="1"></rect></svg>`
        : `<svg viewBox="0 0 24 24" fill="currentColor"><polygon points="8 5 19 12 8 19 8 5"></polygon></svg>`;
    }
    const curDiv = state.player.wave_diversity || state.settings.wave_diversity || "default";
    const curMood = state.player.wave_mood || state.settings.wave_mood || "all";
    const curLang = state.player.wave_language || state.settings.wave_language || "any";
    hero.querySelectorAll("[data-wave-div]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.waveDiv === curDiv);
    });
    hero.querySelectorAll("[data-wave-mood]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.waveMood === curMood);
    });
    hero.querySelectorAll("[data-wave-lang]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.waveLang === curLang);
    });
  }

  async function loadView(view, forceRefresh = false) {
    const reqSeq = ++state.viewReqSeq;
    clearPagination();
    state.view = view;
    state.navStack = [];
    state.activePlaylistArgs = null;
    state.activePlaylistDetail = null;
    state.activeAlbumId = null;
    state.activeAlbumDetail = null;
    state.activeArtist = null;
    state.activeTrackDetail = null;
    state.listFilter = { query: "", sort: "default" };
    els.backBtn.classList.add("hidden");
    els.viewTitle.textContent = viewTitleFor(view);
    setNavActive(view);
    els.content.scrollTop = 0;

    if (view === "home") {
      await loadHomeView(forceRefresh, reqSeq);
    } else if (view === "wave") {
      renderWaveView();
      animateContentIn();
    } else if (view === "search") {
      await loadSearchView();
    } else if (view === "likes") {
      if (!state.auth.authenticated) {
        renderAuthGate(t("gate_likes_title"), t("gate_likes_desc"));
        return;
      }
      renderSkeleton();
      try {
        const page = await ipc("get_likes", { page: 0 });
        if (reqSeq !== state.viewReqSeq) return;
        page.items.forEach((tr) => state.likedIds.add(tr.id));
        els.content.innerHTML = `${renderFilterToolbarHTML()}<div id="filtered-track-host"></div>`;
        const host = document.getElementById("filtered-track-host");
        bindFilteredTrackList(host, page.items);
        setupPagination({
          cmd: "get_likes",
          hasMore: page.has_more,
          nextPage: page.next_page,
          kind: "tracks",
          hostEl: host,
        });
      } catch (e) {
        showToast(e.message, "error");
      }
    } else if (view === "dislikes") {
      if (!state.auth.authenticated) {
        renderAuthGate(t("gate_dislikes_title"), t("gate_dislikes_desc"));
        return;
      }
      renderSkeleton();
      try {
        const page = await ipc("get_dislikes", { page: 0 });
        if (reqSeq !== state.viewReqSeq) return;
        page.items.forEach((tr) => state.dislikedIds.add(tr.id));
        if (!page.items.length) {
          state.activeTracks = [];
          els.content.innerHTML = renderDislikesEmptyHTML();
          animateContentIn();
          return;
        }
        const total = typeof page.total === "number" ? page.total : page.items.length;
        els.content.innerHTML = `${renderDislikesBannerHTML(total)}${renderFilterToolbarHTML()}<div id="filtered-track-host"></div>`;
        animateContentIn();
        const host = document.getElementById("filtered-track-host");
        bindFilteredTrackList(host, page.items);
        setupPagination({
          cmd: "get_dislikes",
          hasMore: page.has_more,
          nextPage: page.next_page,
          kind: "tracks",
          hostEl: host,
        });
      } catch (e) {
        showToast(e.message, "error");
      }
    } else if (view === "playlists") {
      if (!state.auth.authenticated) {
        renderAuthGate(t("gate_playlists_title"), t("gate_playlists_desc"));
        return;
      }
      renderSkeleton();
      try {
        const pls = await ipc("get_user_playlists");
        if (reqSeq !== state.viewReqSeq) return;
        state.ownPlaylists = pls.filter((p) => p.editable);
        if (!pls.length) {
          els.content.innerHTML = `${renderPlaylistsTopBarHTML()}${renderEmptyWithTitle(t("no_playlists_title"), t("no_playlists_desc"))}`;
          bindPlaylistsTopBar();
          return;
        }
        els.content.innerHTML = `${renderPlaylistsTopBarHTML()}${renderPlaylistGridHTML(pls)}`;
        animateContentIn();
        bindPlaylistsTopBar();
        bindPlaylistCards(els.content);
      } catch (e) {
        showToast(e.message, "error");
      }
    } else if (view === "artists") {
      if (!state.auth.authenticated) {
        renderAuthGate(t("gate_artists_title"), t("gate_artists_desc"));
        return;
      }
      renderSkeleton();
      try {
        const artists = await ipc("get_liked_artists");
        if (reqSeq !== state.viewReqSeq) return;
        if (!artists.length) {
          els.content.innerHTML = renderEmptyWithTitle(t("no_artists_title"), t("no_artists_desc"));
          animateContentIn();
          return;
        }
        els.content.innerHTML = renderArtistGridHTML(artists);
        animateContentIn();
        bindArtistCards(els.content);
      } catch (e) {
        showToast(e.message, "error");
      }
    } else if (view === "albums") {
      if (!state.auth.authenticated) {
        renderAuthGate(t("gate_albums_title"), t("gate_albums_desc"));
        return;
      }
      renderSkeleton();
      try {
        const albums = await ipc("get_liked_albums");
        if (reqSeq !== state.viewReqSeq) return;
        if (!albums.length) {
          els.content.innerHTML = renderEmptyWithTitle(t("no_albums_title"), t("no_albums_desc"));
          animateContentIn();
          return;
        }
        els.content.innerHTML = renderAlbumGridHTML(albums);
        animateContentIn();
        bindAlbumCards(els.content);
      } catch (e) {
        showToast(e.message, "error");
      }
    } else if (view === "history") {
      renderSkeleton();
      try {
        const tracks = await ipc("get_history");
        if (reqSeq !== state.viewReqSeq) return;
        els.content.innerHTML = `${renderFilterToolbarHTML()}<div id="filtered-track-host"></div>`;
        bindFilteredTrackList(document.getElementById("filtered-track-host"), tracks);
      } catch (e) {
        showToast(e.message, "error");
      }
    } else if (view === "settings") {
      ipc("get_audio_devices")
        .then((devs) => {
          if (Array.isArray(devs)) state.audioDevices = devs;
          if (state.view === "settings") renderSettingsView();
        })
        .catch(() => {});
      renderSettingsView();
      animateContentIn();
    }
  }

  const EQ_PRESETS = {
    flat: [0, 0, 0, 0, 0],
    bass: [6, 3.5, 0, -1, 1],
    vocal: [-2, -1, 3.5, 4, 1.5],
    electronic: [5, 2, -1.5, 3, 4.5],
    rock: [4.5, 1.5, -1, 2.5, 4],
    acoustic: [2.5, 1, 1.5, 2, 3],
  };
  const EQ_BAND_LABELS = ["60 Hz", "230 Hz", "910 Hz", "3.6 kHz", "14 kHz"];

  function renderSettingsView() {
    const s = state.settings;
    const waveDiv = state.player.wave_diversity || s.wave_diversity || "default";
    const waveMood = state.player.wave_mood || s.wave_mood || "all";
    const waveLang = state.player.wave_language || s.wave_language || "any";
    const eqBands = Array.isArray(s.eq_bands) && s.eq_bands.length === 5 ? s.eq_bands : [0, 0, 0, 0, 0];
    const user = state.auth.user;

    const qualityOpts = [
      ["max", t("set_q_max")],
      ["high", t("set_q_high")],
      ["medium", t("set_q_med")],
      ["low", t("set_q_low")],
    ];
    const crossfadeOpts = [
      [0, t("set_off")],
      [2, `2${t("sec_short")}`],
      [4, `4${t("sec_short")}`],
      [6, `6${t("sec_short")}`],
    ];
    const seekOpts = [5, 10, 15];
    const waveOpts = [
      ["default", t("wave_div_default")],
      ["favorite", t("wave_div_favorite")],
      ["popular", t("wave_div_popular")],
      ["discover", t("wave_div_discover")],
    ];
    const moodOpts = [
      ["all", t("wave_mood_all")],
      ["active", t("wave_mood_active")],
      ["fun", t("wave_mood_fun")],
      ["calm", t("wave_mood_calm")],
      ["sad", t("wave_mood_sad")],
    ];
    const langOpts = [
      ["any", t("wave_lang_any")],
      ["russian", t("wave_lang_russian")],
      ["not-russian", t("wave_lang_not_russian")],
      ["without-words", t("wave_lang_without_words")],
    ];
    const eqPresetEntries = [
      ["flat", t("eq_flat")],
      ["bass", t("eq_bass")],
      ["vocal", t("eq_vocal")],
      ["electronic", t("eq_electronic")],
      ["rock", t("eq_rock")],
      ["acoustic", t("eq_acoustic")],
    ];
    const accentKeys = Object.keys(ACCENT_THEMES);

    const devOptionsHtml = [
      `<option value="" ${!s.output_device ? "selected" : ""}>${esc(t("set_dev_default"))}</option>`,
      ...state.audioDevices.map(
        (d) =>
          `<option value="${esc(d.name)}" ${s.output_device === d.name ? "selected" : ""}>${esc(d.name)}${d.is_default ? " ★" : ""}</option>`
      ),
    ].join("");

    const accountSub = user
      ? `${esc(user.display_name)}${user.has_plus ? (state.lang === "en" ? " · Yandex Plus" : " · Яндекс Плюс") : ""}`
      : esc(t("set_account_guest"));

    const accountActions = user
      ? `<div style="display:flex;gap:8px;flex-shrink:0">
           <button id="set-sync-btn" class="btn-ghost" type="button" style="padding:6px 14px;font-size:12px">${esc(t("set_sync_now"))}</button>
           <button id="set-logout-btn" class="btn-ghost" type="button" style="padding:6px 14px;font-size:12px">${esc(t("sign_out"))}</button>
         </div>`
      : `<button id="set-login-btn" class="btn-primary" type="button" style="padding:6px 16px;font-size:12px">${esc(t("sign_in"))}</button>`;

    els.content.innerHTML = `
      <div class="settings-stack">
        <div class="settings-card">
          <div class="settings-card-title">${esc(t("set_sec_playback"))}</div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_autoplay"))}</span>
              <span class="setting-desc">${esc(t("set_autoplay_desc"))}</span>
            </div>
            <button id="set-toggle-autoplay" class="toggle-switch ${s.autoplay ? "on" : ""}" type="button" role="switch" aria-checked="${s.autoplay}"></button>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_quality"))}</span>
              <span class="setting-desc">${esc(t("set_quality_desc"))}</span>
            </div>
            <div class="seg-control">
              ${qualityOpts
                .map(
                  ([val, lbl]) =>
                    `<button class="seg-btn ${s.audio_quality === val ? "active" : ""}" data-set-quality="${val}" type="button">${esc(lbl)}</button>`
                )
                .join("")}
            </div>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_crossfade"))}</span>
              <span class="setting-desc">${esc(t("set_crossfade_desc"))}</span>
            </div>
            <div class="seg-control">
              ${crossfadeOpts
                .map(
                  ([val, lbl]) =>
                    `<button class="seg-btn ${Number(s.crossfade_secs || 0) === val ? "active" : ""}" data-set-crossfade="${val}" type="button">${esc(lbl)}</button>`
                )
                .join("")}
            </div>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_normalize"))}</span>
              <span class="setting-desc">${esc(t("set_normalize_desc"))}</span>
            </div>
            <button id="set-toggle-normalize" class="toggle-switch ${s.normalize_volume ? "on" : ""}" type="button" role="switch" aria-checked="${s.normalize_volume}"></button>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_output_dev"))}</span>
              <span class="setting-desc">${esc(t("set_output_dev_desc"))}</span>
            </div>
            <select id="set-output-device" class="set-select">${devOptionsHtml}</select>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_restore_sess"))}</span>
              <span class="setting-desc">${esc(t("set_restore_sess_desc"))}</span>
            </div>
            <button id="set-toggle-restore" class="toggle-switch ${s.restore_session ? "on" : ""}" type="button" role="switch" aria-checked="${s.restore_session}"></button>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_seek_step"))}</span>
              <span class="setting-desc">${esc(t("set_seek_step_desc"))}</span>
            </div>
            <div class="seg-control">
              ${seekOpts
                .map(
                  (sec) =>
                    `<button class="seg-btn ${Number(s.seek_step_secs) === sec ? "active" : ""}" data-set-seek="${sec}" type="button">${sec}${esc(t("sec_short"))}</button>`
                )
                .join("")}
            </div>
          </div>
        </div>

        <div class="settings-card">
          <div class="settings-card-title">${esc(t("set_sec_eq"))}</div>
          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_eq_enable"))}</span>
              <span class="setting-desc">${esc(t("set_eq_desc"))}</span>
            </div>
            <button id="set-toggle-eq" class="toggle-switch ${s.eq_enabled ? "on" : ""}" type="button" role="switch" aria-checked="${s.eq_enabled}"></button>
          </div>
          <div id="eq-panel" class="eq-panel ${s.eq_enabled ? "" : "disabled"}">
            <div class="eq-presets">
              ${eqPresetEntries
                .map(
                  ([key, lbl]) =>
                    `<button class="seg-btn ${s.eq_preset === key ? "active" : ""}" data-eq-preset="${key}" type="button">${esc(lbl)}</button>`
                )
                .join("")}
            </div>
            <div class="eq-bands-grid">
              ${EQ_BAND_LABELS.map((freq, idx) => {
                const val = Number(eqBands[idx] || 0);
                const sign = val > 0 ? "+" : "";
                return `
                  <div class="eq-band">
                    <span class="eq-db" data-eq-db="${idx}">${sign}${val.toFixed(1)} dB</span>
                    <div class="eq-slider-wrap">
                      <input class="eq-slider" data-eq-band="${idx}" type="range" min="-12" max="12" step="0.5" value="${val}" />
                    </div>
                    <span class="eq-freq">${freq}</span>
                  </div>`;
              }).join("")}
            </div>
          </div>
        </div>

        <div class="settings-card">
          <div class="settings-card-title">${esc(t("set_sec_wave"))}</div>
          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_wave_div"))}</span>
              <span class="setting-desc">${esc(t("set_wave_div_desc"))}</span>
            </div>
            <div class="seg-control">
              ${waveOpts
                .map(
                  ([val, lbl]) =>
                    `<button class="seg-btn ${waveDiv === val ? "active" : ""}" data-set-wdiv="${val}" type="button">${esc(lbl)}</button>`
                )
                .join("")}
            </div>
          </div>
          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_wave_mood"))}</span>
            </div>
            <div class="seg-control">
              ${moodOpts
                .map(
                  ([val, lbl]) =>
                    `<button class="seg-btn ${waveMood === val ? "active" : ""}" data-set-wmood="${val}" type="button">${esc(lbl)}</button>`
                )
                .join("")}
            </div>
          </div>
          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_wave_lang"))}</span>
            </div>
            <div class="seg-control">
              ${langOpts
                .map(
                  ([val, lbl]) =>
                    `<button class="seg-btn ${waveLang === val ? "active" : ""}" data-set-wlang="${val}" type="button">${esc(lbl)}</button>`
                )
                .join("")}
            </div>
          </div>
        </div>

        <div class="settings-card">
          <div class="settings-card-title">${esc(t("set_sec_windows"))}</div>
          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_close_tray"))}</span>
              <span class="setting-desc">${esc(t("set_close_tray_desc"))}</span>
            </div>
            <button id="set-toggle-tray" class="toggle-switch ${s.close_to_tray ? "on" : ""}" type="button" role="switch" aria-checked="${s.close_to_tray}"></button>
          </div>
          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_discord_rpc"))}</span>
              <span class="setting-desc">${esc(t("set_discord_rpc_desc"))}</span>
            </div>
            <button id="set-toggle-discord" class="toggle-switch ${s.discord_rpc ? "on" : ""}" type="button" role="switch" aria-checked="${s.discord_rpc}"></button>
          </div>
          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_discord_cid"))}</span>
              <span class="setting-desc">${esc(t("set_discord_cid_desc"))}</span>
            </div>
            <input id="set-discord-cid" class="set-input" type="text" placeholder="1124055337234858005" value="${esc(s.discord_client_id || "")}" autocomplete="off" spellcheck="false" />
          </div>
        </div>

        <div class="settings-card">
          <div class="settings-card-title">${esc(t("set_sec_appearance"))}</div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_theme"))}</span>
              <span class="setting-desc">${esc(t("set_theme_desc"))}</span>
            </div>
            <div class="seg-control">
              <button class="seg-btn ${s.theme !== "light" ? "active" : ""}" data-set-theme="dark" type="button">${esc(t("theme_dark"))}</button>
              <button class="seg-btn ${s.theme === "light" ? "active" : ""}" data-set-theme="light" type="button">${esc(t("theme_light"))}</button>
            </div>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_lang"))}</span>
              <span class="setting-desc">${esc(t("set_lang_desc"))}</span>
            </div>
            <div class="seg-control">
              <button class="seg-btn ${state.lang === "ru" ? "active" : ""}" data-set-lang="ru" type="button">Русский</button>
              <button class="seg-btn ${state.lang === "en" ? "active" : ""}" data-set-lang="en" type="button">English</button>
            </div>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_accent"))}</span>
              <span class="setting-desc">${esc(t("set_accent_desc"))}</span>
            </div>
            <div class="accent-swatches">
              ${accentKeys
                .map(
                  (k) =>
                    `<button class="accent-dot ${s.accent_color === k ? "active" : ""}" data-set-accent="${k}" style="background:${ACCENT_THEMES[k].accent}" type="button" title="${k}"></button>`
                )
                .join("")}
            </div>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_anims"))}</span>
              <span class="setting-desc">${esc(t("set_anims_desc"))}</span>
            </div>
            <button id="set-toggle-anims" class="toggle-switch ${s.animations_enabled ? "on" : ""}" type="button" role="switch" aria-checked="${s.animations_enabled}"></button>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_badge"))}</span>
              <span class="setting-desc">${esc(t("set_badge_desc"))}</span>
            </div>
            <button id="set-toggle-badge" class="toggle-switch ${s.show_bitrate_badge ? "on" : ""}" type="button" role="switch" aria-checked="${s.show_bitrate_badge}"></button>
          </div>
        </div>

        <div class="settings-card">
          <div class="settings-card-title">${esc(t("set_sec_data"))}</div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_account"))}</span>
              <span class="setting-desc">${accountSub}</span>
            </div>
            ${accountActions}
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">${esc(t("set_clear_hist"))}</span>
              <span class="setting-desc">${esc(t("set_clear_hist_desc"))}</span>
            </div>
            <button id="set-clear-hist" class="btn-ghost" type="button" style="padding:6px 14px;font-size:12px">${esc(t("set_clear_hist_btn"))}</button>
          </div>
        </div>

        <div class="settings-card">
          <div class="settings-card-title">${esc(t("set_sec_shortcuts"))}</div>
          <div class="kbd-grid">
            <div class="kbd-item"><span>${esc(t("kbd_play"))}</span><kbd class="kbd-key">Space</kbd></div>
            <div class="kbd-item"><span>${esc(t("kbd_seek"))}</span><kbd class="kbd-key">← / →</kbd></div>
            <div class="kbd-item"><span>${esc(t("kbd_skip"))}</span><kbd class="kbd-key">Shift + ← / →</kbd></div>
            <div class="kbd-item"><span>${esc(t("kbd_vol"))}</span><kbd class="kbd-key">↑ / ↓</kbd></div>
            <div class="kbd-item"><span>${esc(t("kbd_mute"))}</span><kbd class="kbd-key">M</kbd></div>
            <div class="kbd-item"><span>${esc(t("kbd_fs"))}</span><kbd class="kbd-key">F</kbd></div>
            <div class="kbd-item"><span>${esc(t("kbd_lyrics"))}</span><kbd class="kbd-key">L</kbd></div>
            <div class="kbd-item"><span>${esc(t("kbd_mini"))}</span><kbd class="kbd-key">Ctrl + M</kbd></div>
            <div class="kbd-item"><span>${esc(t("kbd_winfs"))}</span><kbd class="kbd-key">F11</kbd></div>
            <div class="kbd-item"><span>${esc(t("kbd_search"))}</span><kbd class="kbd-key">/ · Ctrl+K</kbd></div>
          </div>
        </div>
      </div>
    `;

    document.getElementById("set-toggle-autoplay").addEventListener("click", (e) => {
      const next = !state.settings.autoplay;
      e.currentTarget.classList.toggle("on", next);
      e.currentTarget.setAttribute("aria-checked", String(next));
      updateSetting({ autoplay: next });
    });

    document.getElementById("set-toggle-normalize").addEventListener("click", (e) => {
      const next = !state.settings.normalize_volume;
      e.currentTarget.classList.toggle("on", next);
      e.currentTarget.setAttribute("aria-checked", String(next));
      updateSetting({ normalize_volume: next });
    });

    document.getElementById("set-toggle-restore").addEventListener("click", (e) => {
      const next = !state.settings.restore_session;
      e.currentTarget.classList.toggle("on", next);
      e.currentTarget.setAttribute("aria-checked", String(next));
      updateSetting({ restore_session: next });
    });

    document.getElementById("set-toggle-eq").addEventListener("click", (e) => {
      const next = !state.settings.eq_enabled;
      e.currentTarget.classList.toggle("on", next);
      e.currentTarget.setAttribute("aria-checked", String(next));
      const panel = document.getElementById("eq-panel");
      if (panel) panel.classList.toggle("disabled", !next);
      updateSetting({ eq_enabled: next });
    });

    els.content.querySelectorAll("[data-eq-preset]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const key = btn.dataset.eqPreset;
        const bands = [...(EQ_PRESETS[key] || EQ_PRESETS.flat)];
        els.content.querySelectorAll("[data-eq-preset]").forEach((b) => b.classList.toggle("active", b === btn));
        bands.forEach((v, i) => {
          const sl = els.content.querySelector(`[data-eq-band="${i}"]`);
          const db = els.content.querySelector(`[data-eq-db="${i}"]`);
          if (sl) sl.value = String(v);
          if (db) db.textContent = `${v > 0 ? "+" : ""}${v.toFixed(1)} dB`;
        });
        const eqTog = document.getElementById("set-toggle-eq");
        const panel = document.getElementById("eq-panel");
        if (eqTog && !state.settings.eq_enabled) {
          eqTog.classList.add("on");
          eqTog.setAttribute("aria-checked", "true");
          if (panel) panel.classList.remove("disabled");
        }
        updateSetting({ eq_enabled: true, eq_preset: key, eq_bands: bands });
      });
    });

    els.content.querySelectorAll("[data-eq-band]").forEach((sl) => {
      sl.addEventListener("input", () => {
        const idx = Number(sl.dataset.eqBand);
        const val = Number(sl.value);
        const bands = Array.isArray(state.settings.eq_bands) ? [...state.settings.eq_bands] : [0, 0, 0, 0, 0];
        bands[idx] = val;
        const db = els.content.querySelector(`[data-eq-db="${idx}"]`);
        if (db) db.textContent = `${val > 0 ? "+" : ""}${val.toFixed(1)} dB`;
        els.content.querySelectorAll("[data-eq-preset]").forEach((b) => b.classList.remove("active"));
        const eqTog = document.getElementById("set-toggle-eq");
        const panel = document.getElementById("eq-panel");
        if (eqTog && !state.settings.eq_enabled) {
          eqTog.classList.add("on");
          eqTog.setAttribute("aria-checked", "true");
          if (panel) panel.classList.remove("disabled");
        }
        updateSetting({ eq_enabled: true, eq_preset: "custom", eq_bands: bands });
      });
    });

    document.getElementById("set-output-device").addEventListener("change", (e) => {
      const val = e.currentTarget.value || "";
      updateSetting({ output_device: val });
    });

    document.getElementById("set-toggle-tray").addEventListener("click", (e) => {
      const next = !state.settings.close_to_tray;
      e.currentTarget.classList.toggle("on", next);
      e.currentTarget.setAttribute("aria-checked", String(next));
      updateSetting({ close_to_tray: next });
    });

    document.getElementById("set-toggle-discord").addEventListener("click", (e) => {
      const next = !state.settings.discord_rpc;
      e.currentTarget.classList.toggle("on", next);
      e.currentTarget.setAttribute("aria-checked", String(next));
      updateSetting({ discord_rpc: next });
    });

    document.getElementById("set-discord-cid").addEventListener("change", (e) => {
      updateSetting({ discord_client_id: e.currentTarget.value.trim() });
    });

    document.getElementById("set-toggle-anims").addEventListener("click", (e) => {
      const next = !state.settings.animations_enabled;
      e.currentTarget.classList.toggle("on", next);
      e.currentTarget.setAttribute("aria-checked", String(next));
      updateSetting({ animations_enabled: next });
    });

    document.getElementById("set-toggle-badge").addEventListener("click", (e) => {
      const next = !state.settings.show_bitrate_badge;
      e.currentTarget.classList.toggle("on", next);
      e.currentTarget.setAttribute("aria-checked", String(next));
      updateSetting({ show_bitrate_badge: next });
    });

    els.content.querySelectorAll("[data-set-quality]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const val = btn.dataset.setQuality;
        els.content.querySelectorAll("[data-set-quality]").forEach((b) => b.classList.toggle("active", b === btn));
        updateSetting({ audio_quality: val });
      });
    });

    els.content.querySelectorAll("[data-set-crossfade]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const val = Number(btn.dataset.setCrossfade);
        els.content.querySelectorAll("[data-set-crossfade]").forEach((b) => b.classList.toggle("active", b === btn));
        updateSetting({ crossfade_secs: val });
      });
    });

    els.content.querySelectorAll("[data-set-seek]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const sec = Number(btn.dataset.setSeek);
        els.content.querySelectorAll("[data-set-seek]").forEach((b) => b.classList.toggle("active", b === btn));
        updateSetting({ seek_step_secs: sec });
      });
    });

    els.content.querySelectorAll("[data-set-wdiv]").forEach((btn) => {
      btn.addEventListener("click", () => setWaveSettings({ diversity: btn.dataset.setWdiv }));
    });
    els.content.querySelectorAll("[data-set-wmood]").forEach((btn) => {
      btn.addEventListener("click", () => setWaveSettings({ mood_energy: btn.dataset.setWmood }));
    });
    els.content.querySelectorAll("[data-set-wlang]").forEach((btn) => {
      btn.addEventListener("click", () => setWaveSettings({ language: btn.dataset.setWlang }));
    });

    els.content.querySelectorAll("[data-set-theme]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const th = btn.dataset.setTheme;
        if (th !== state.settings.theme) {
          updateSetting({ theme: th });
        }
      });
    });

    els.content.querySelectorAll("[data-set-lang]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const l = btn.dataset.setLang;
        if (l !== state.lang) {
          updateSetting({ language: l });
        }
      });
    });

    els.content.querySelectorAll("[data-set-accent]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const acc = btn.dataset.setAccent;
        els.content.querySelectorAll("[data-set-accent]").forEach((b) => b.classList.toggle("active", b === btn));
        updateSetting({ accent_color: acc });
      });
    });

    const syncBtn = document.getElementById("set-sync-btn");
    if (syncBtn) {
      syncBtn.addEventListener("click", async () => {
        try {
          await ipc("sync_now");
          showToast(t("synced_toast"), "success");
        } catch (e) {
          showToast(e.message, "error");
        }
      });
    }
    const logoutBtn = document.getElementById("set-logout-btn");
    if (logoutBtn) {
      logoutBtn.addEventListener("click", () => {
        ipc("logout").catch((e) => showToast(e.message, "error"));
      });
    }
    const loginBtn = document.getElementById("set-login-btn");
    if (loginBtn) {
      loginBtn.addEventListener("click", openYandexLogin);
    }
    document.getElementById("set-clear-hist").addEventListener("click", async () => {
      try {
        await ipc("clear_history");
        showToast(t("set_hist_cleared"), "success");
      } catch (e) {
        showToast(e.message, "error");
      }
    });
  }

  async function loadHomeView(forceRefresh = false, reqSeq = state.viewReqSeq) {
    if (!state.cache.home || forceRefresh) {
      renderSkeleton();
      try {
        state.cache.home = await ipc("get_home");
      } catch (e) {
        showToast(e.message, "error");
        return;
      }
    }
    if (reqSeq !== state.viewReqSeq || state.view !== "home") return;

    const home = state.cache.home;
    let html = `<div id="home-wave-slot">${renderWaveHeroHTML({ large: false, orbId: "home-wave-btn" })}</div>`;

    if (home.personal_playlists && home.personal_playlists.length) {
      html += `<div class="section-block"><div class="section-heading">${esc(t("home_personal"))}</div>${renderPlaylistGridHTML(
        home.personal_playlists
      )}</div>`;
    }

    if (home.new_releases && home.new_releases.length) {
      html += `<div class="section-block"><div class="section-heading">${esc(t("home_releases"))}</div>${renderAlbumGridHTML(
        home.new_releases.slice(0, 12)
      )}</div>`;
    }

    if (home.chart_tracks && home.chart_tracks.length) {
      html += `<div class="section-block"><div class="section-heading">${esc(t("home_chart"))}</div><div id="home-chart-tracks">${renderTracksHTML(
        home.chart_tracks
      )}</div></div>`;
    }

    els.content.innerHTML = html;
    animateContentIn();
    bindWaveHeroEvents(els.content, "home-wave-btn");
    bindPlaylistCards(els.content);
    bindAlbumCards(els.content);
    const chartHost = document.getElementById("home-chart-tracks");
    if (chartHost) bindTrackListEvents(chartHost, home.chart_tracks || []);
  }

  function renderWaveView() {
    if (!state.auth.authenticated) {
      renderAuthGate(t("wave_title"), t("wave_need_login"));
      return;
    }

    const waveQueue = state.player.wave_mode ? state.player.queue || [] : [];
    const curIdx = state.player.current_index != null ? state.player.current_index : 0;
    let html = renderWaveHeroHTML({ large: true, orbId: "wave-main-orb" });

    if (waveQueue.length > 0) {
      const currentTrack = waveQueue[curIdx];
      const upcoming = waveQueue.slice(curIdx + 1);

      if (currentTrack) {
        html += `
          <div class="section-block" style="margin-bottom:20px">
            <div class="section-heading">${esc(t("wave_now"))}</div>
            <div id="wave-current-host" class="wave-current-wrap">
              ${renderSingleTrackRowHTML(currentTrack, curIdx, {
                displayNum: curIdx + 1,
                waveQueueIdx: curIdx,
              })}
            </div>
          </div>
        `;
      }

      if (upcoming.length > 0) {
        const fadeSteps = [0.95, 0.84, 0.72, 0.61, 0.50, 0.41, 0.34, 0.28, 0.24, 0.21];
        const rowsHtml = upcoming
          .map((tr, off) => {
            const actualIdx = curIdx + 1 + off;
            const op = fadeSteps[Math.min(off, fadeSteps.length - 1)];
            return renderSingleTrackRowHTML(tr, actualIdx, {
              displayNum: off + 1,
              waveQueueIdx: actualIdx,
              extraClass: "wave-fade-row",
              extraStyle: `--wave-op:${op}`,
            });
          })
          .join("");

        html += `
          <div class="section-block">
            <div class="wave-section-head">
              <div class="section-heading" style="margin-bottom:0">${esc(t("up_next_wave"))}</div>
              <div class="wave-queue-meta">${upcoming.length} ${esc(t("wave_in_queue"))}</div>
            </div>
            <div id="wave-tracks" class="wave-upcoming-list">${rowsHtml}</div>
          </div>
        `;
      }
    }

    const prevScroll = els.content.scrollTop;
    els.content.innerHTML = html;
    bindWaveHeroEvents(els.content, "wave-main-orb");
    const curHost = document.getElementById("wave-current-host");
    if (curHost) bindTrackRows([...curHost.querySelectorAll(".track-row")], waveQueue);
    const upHost = document.getElementById("wave-tracks");
    if (upHost) {
      state.activeTracks = waveQueue;
      bindTrackRows([...upHost.querySelectorAll(".track-row")], waveQueue);
    }
    els.content.scrollTop = prevScroll;
  }

  async function loadSearchView() {
    const reqSeq = ++state.viewReqSeq;
    clearPagination();
    const q = state.searchQuery.trim();
    if (!q) {
      els.content.innerHTML = `
        <div class="empty-state">
          <div class="empty-glyph">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
              <circle cx="11" cy="11" r="7.5"></circle>
              <line x1="20" y1="20" x2="16.4" y2="16.4"></line>
            </svg>
          </div>
          <div class="empty-title">${esc(t("search_empty_title"))}</div>
          <div class="empty-desc">${esc(t("search_empty_desc"))}</div>
        </div>
      `;
      els.globalSearch.focus();
      return;
    }

    els.viewTitle.textContent = `${t("search_prefix")}: ${q}`;
    renderSkeleton();
    try {
      const res = await ipc("search", { query: q });
      if (reqSeq !== state.viewReqSeq || state.view !== "search") return;

      const tracksPage = res.tracks || { items: [], has_more: false, next_page: 1 };
      const artists = res.artists || [];
      const albums = res.albums || [];
      const playlists = res.playlists || [];

      let html = "";
      if (artists.length > 0) {
        html += `<div class="section-block"><div class="section-heading">${esc(t("search_artists"))}</div>${renderArtistGridHTML(
          artists.slice(0, 6)
        )}</div>`;
      }
      if (albums.length > 0) {
        html += `<div class="section-block"><div class="section-heading">${esc(t("search_albums"))}</div>${renderAlbumGridHTML(
          albums.slice(0, 6)
        )}</div>`;
      }
      if (playlists.length > 0) {
        html += `<div class="section-block"><div class="section-heading">${esc(t("search_playlists"))}</div>${renderPlaylistGridHTML(
          playlists.slice(0, 6)
        )}</div>`;
      }
      html += `<div class="section-block"><div class="section-heading">${esc(t("search_tracks"))}</div><div id="search-tracks">${renderTracksHTML(
        tracksPage.items
      )}</div></div>`;

      els.content.innerHTML = html;
      bindArtistCards(els.content);
      bindAlbumCards(els.content);
      bindPlaylistCards(els.content);

      const host = document.getElementById("search-tracks");
      if (host) {
        bindTrackListEvents(host, tracksPage.items);
        setupPagination({
          cmd: "search_tracks_page",
          hasMore: tracksPage.has_more,
          nextPage: tracksPage.next_page,
          extraPayload: { query: q },
          kind: "tracks",
          hostEl: host,
        });
      }
    } catch (e) {
      showToast(e.message, "error");
    }
  }

  async function openPlaylist(ownerUid, kind, pushHistory = true) {
    const reqSeq = ++state.viewReqSeq;
    clearPagination();
    if (pushHistory) pushCurrentRoute();
    state.view = "playlist_detail";
    state.activePlaylistArgs = { owner_uid: ownerUid, kind };
    state.activeAlbumId = null;
    state.activeArtist = null;
    state.activeTrackDetail = null;
    els.backBtn.classList.remove("hidden");
    els.viewTitle.textContent = t("playlist");
    setNavActive(null);
    els.content.scrollTop = 0;
    renderSkeleton();

    try {
      const detail = await ipc("get_playlist_detail", { owner_uid: ownerUid, kind });
      if (reqSeq !== state.viewReqSeq) return;
      state.activePlaylistDetail = detail;
      state.listFilter = { query: "", sort: "default" };
      const s = detail.summary;
      const tracks = detail.tracks || [];
      els.viewTitle.textContent = s.title;

      els.content.innerHTML = `
        <div class="detail-hero">
          <img class="detail-cover" src="${esc(artSrc(s.artwork_url))}" alt="" />
          <div class="detail-meta">
            <span class="detail-kicker">${esc(t("playlist"))}</span>
            <h2 class="detail-title">${esc(s.title)}</h2>
            <div class="detail-sub">${esc(s.owner_name)} · ${tracks.length} ${esc(t("tracks_word"))}</div>
            <div class="detail-actions">
              <button id="pl-play-all" class="btn-primary">${esc(t("play_all"))}</button>
              <button id="pl-shuffle-all" class="btn-ghost">${esc(t("shuffle"))}</button>
              ${s.editable ? `<button id="pl-delete-btn" class="btn-danger" type="button">${esc(t("delete_playlist"))}</button>` : ""}
            </div>
          </div>
        </div>
        ${renderFilterToolbarHTML()}
        <div id="pl-tracks"></div>
      `;

      const host = document.getElementById("pl-tracks");
      if (host) bindFilteredTrackList(host, tracks);
      const plKey = `${s.owner_uid}:${s.kind}`;
      document.getElementById("pl-play-all").addEventListener("click", () => {
        if (isCardSourceActive("playlist", plKey)) {
          ipc("toggle_play").catch((e) => showToast(e.message, "error"));
          return;
        }
        const list = state.activeTracks.length ? state.activeTracks : tracks;
        if (list.length) {
          setPlaybackSource("playlist", plKey, tracks);
          ipc("play_queue", { tracks: list, index: 0 });
        }
      });
      document.getElementById("pl-shuffle-all").addEventListener("click", () => {
        const list = state.activeTracks.length ? state.activeTracks : tracks;
        if (!list.length) return;
        setPlaybackSource("playlist", plKey, tracks);
        ipc("play_queue", { tracks: shuffleCopy(list), index: 0 });
      });
      syncCardPlaybackStates();
      const delBtn = document.getElementById("pl-delete-btn");
      if (delBtn) {
        delBtn.addEventListener("click", () => openDeletePlaylistModal(s.kind, s.title));
      }
    } catch (e) {
      showToast(e.message, "error");
    }
  }

  async function openAlbum(albumId, pushHistory = true) {
    const reqSeq = ++state.viewReqSeq;
    clearPagination();
    if (pushHistory) pushCurrentRoute();
    state.view = "album_detail";
    state.activeAlbumId = albumId;
    state.activePlaylistArgs = null;
    state.activeArtist = null;
    state.activeTrackDetail = null;
    els.backBtn.classList.remove("hidden");
    els.viewTitle.textContent = t("album");
    setNavActive(null);
    els.content.scrollTop = 0;
    renderSkeleton();

    try {
      const detail = await ipc("get_album_detail", { album_id: albumId });
      if (reqSeq !== state.viewReqSeq) return;
      state.activeAlbumDetail = detail;
      const s = detail.summary;
      const isSaved = !!(s.liked || state.likedAlbumIds.has(s.id));
      s.liked = isSaved;
      const tracks = detail.tracks || [];
      els.viewTitle.textContent = s.title;

      const artistHtml = s.artist_id
        ? `<span class="artist-link" id="alb-artist-link" data-artist-id="${s.artist_id}">${esc(s.artist)}</span>`
        : esc(s.artist);
      const kicker = s.album_type === "single" ? t("single") : t("album");

      els.content.innerHTML = `
        <div class="detail-hero">
          <img class="detail-cover" src="${esc(artSrc(s.artwork_url))}" alt="" />
          <div class="detail-meta">
            <span class="detail-kicker">${esc(kicker)}</span>
            <h2 class="detail-title">${esc(s.title)}</h2>
            <div class="detail-sub">${artistHtml}${s.year ? ` · ${s.year}` : ""} · ${tracks.length} ${esc(t("tracks_word"))}</div>
            <div class="detail-actions">
              <button id="alb-play-all" class="btn-primary">${esc(t("play_all"))}</button>
              <button id="alb-shuffle-all" class="btn-ghost">${esc(t("shuffle"))}</button>
              <button id="alb-save-btn" class="btn-ghost ${isSaved ? "following" : ""}" type="button">${esc(isSaved ? t("saved_album") : t("save_album"))}</button>
              <button id="alb-wave-btn" class="btn-ghost">${esc(t("wave_by_album"))}</button>
            </div>
          </div>
        </div>
        <div id="alb-tracks">${renderTracksHTML(tracks)}</div>
      `;
      animateContentIn();

      const alink = document.getElementById("alb-artist-link");
      if (alink) {
        alink.addEventListener("click", (ev) => {
          ev.stopPropagation();
          openArtistOrPicker(s, alink);
        });
      }

      const host = document.getElementById("alb-tracks");
      if (host) bindTrackListEvents(host, tracks);
      const albKey = String(s.id);
      document.getElementById("alb-play-all").addEventListener("click", () => {
        if (isCardSourceActive("album", albKey)) {
          ipc("toggle_play").catch((e) => showToast(e.message, "error"));
          return;
        }
        if (tracks.length) {
          setPlaybackSource("album", albKey, tracks);
          ipc("play_queue", { tracks, index: 0 });
        }
      });
      document.getElementById("alb-shuffle-all").addEventListener("click", () => {
        if (!tracks.length) return;
        setPlaybackSource("album", albKey, tracks);
        ipc("play_queue", { tracks: shuffleCopy(tracks), index: 0 });
      });
      syncCardPlaybackStates();
      const saveBtn = document.getElementById("alb-save-btn");
      saveBtn.addEventListener("click", async () => {
        if (!state.auth.authenticated) {
          showToast(t("sign_in_to_like"), "info");
          return;
        }
        const next = !s.liked;
        try {
          const res = await ipc("toggle_album_like", { album_id: s.id, like: next });
          s.liked = !!res.liked;
          if (s.liked) state.likedAlbumIds.add(s.id);
          else state.likedAlbumIds.delete(s.id);
          saveBtn.classList.toggle("following", s.liked);
          saveBtn.textContent = s.liked ? t("saved_album") : t("save_album");
        } catch (e) {
          showToast(e.message, "error");
        }
      });
      document.getElementById("alb-wave-btn").addEventListener("click", () => {
        startWaveStation(`album:${s.id}`, s.title);
      });
    } catch (e) {
      showToast(e.message, "error");
    }
  }

  // --- Artist Profile (Paginated Tracks & Albums + Direct Like Artist!) ---
  async function openArtist(artistId, pushHistory = true, initialTab = "popular") {
    if (!artistId) return;
    const reqSeq = ++state.viewReqSeq;
    clearPagination();
    if (pushHistory) pushCurrentRoute();
    state.view = "artist_profile";
    state.activePlaylistArgs = null;
    state.activeAlbumId = null;
    state.activeTrackDetail = null;
    els.backBtn.classList.remove("hidden");
    els.viewTitle.textContent = t("artist");
    setNavActive(null);
    els.content.scrollTop = 0;
    renderSkeleton();

    try {
      const data = await ipc("get_artist_profile", { artist_id: artistId });
      if (reqSeq !== state.viewReqSeq) return;
      if (state.likedArtistIds.has(data.artist.id)) data.artist.liked = true;

      state.activeArtist = {
        data,
        tracksPage: null,
        albumsPage: null,
        tab: initialTab,
      };
      renderArtistProfile();
    } catch (e) {
      showToast(e.message, "error");
    }
  }

  function renderArtistProfile() {
    const a = state.activeArtist;
    if (!a) return;
    const art = a.data.artist;
    els.viewTitle.textContent = art.name;

    const stats = [];
    if (art.likes_count > 0) stats.push(`${fmtCount(art.likes_count)} ${t("likes_word")}`);
    if (a.data.track_count > 0) stats.push(`${fmtCount(a.data.track_count)} ${t("tracks_word")}`);
    if (a.data.album_count > 0) stats.push(`${fmtCount(a.data.album_count)} ${t("albums_word")}`);
    if (art.genres && art.genres.length) stats.push(art.genres.join(", "));

    els.content.innerHTML = `
      <div class="artist-hero-wrap">
        <div class="artist-hero">
          <img class="artist-avatar-lg" src="${esc(artSrc(art.avatar_url))}" alt="" />
          <div class="artist-meta">
            <span class="detail-kicker">${esc(t("artist"))}</span>
            <h2 class="artist-title">${esc(art.name)}</h2>
            <div class="artist-stats">${esc(stats.join(" · "))}</div>
            <div class="detail-actions">
              <button id="artist-play-all" class="btn-primary">${esc(t("play_all"))}</button>
              <button id="artist-shuffle-all" class="btn-ghost">${esc(t("shuffle"))}</button>
              <button id="artist-wave-btn" class="btn-ghost">${esc(t("wave_by_artist"))}</button>
              <button id="artist-follow-btn" class="btn-ghost ${art.liked ? "following" : ""}">${esc(
                art.liked ? t("following") : t("follow")
              )}</button>
            </div>
          </div>
        </div>
      </div>

      <div class="tabs-bar">
        <button class="tab-btn ${a.tab === "popular" ? "active" : ""}" data-atab="popular">${esc(t("artist_tab_popular"))}</button>
        <button class="tab-btn ${a.tab === "tracks" ? "active" : ""}" data-atab="tracks">${esc(t("artist_tab_tracks"))}</button>
        <button class="tab-btn ${a.tab === "albums" ? "active" : ""}" data-atab="albums">${esc(t("artist_tab_albums"))}</button>
        <button class="tab-btn ${a.tab === "similar" ? "active" : ""}" data-atab="similar">${esc(t("artist_tab_similar"))}</button>
      </div>

      <div id="artist-tab-body"></div>
    `;

    document.getElementById("artist-play-all").addEventListener("click", () => {
      const list = a.data.popular_tracks;
      if (list && list.length) {
        state.playbackSource = null;
        ipc("play_queue", { tracks: list, index: 0 });
      }
    });

    document.getElementById("artist-wave-btn").addEventListener("click", () => {
      startWaveStation(`artist:${art.id}`, art.name);
    });

    document.getElementById("artist-shuffle-all").addEventListener("click", () => {
      const pool = a.tracksPage && a.tracksPage.items.length ? a.tracksPage.items : a.data.popular_tracks;
      if (!pool || !pool.length) return;
      state.playbackSource = null;
      ipc("play_queue", { tracks: shuffleCopy(pool), index: 0 });
    });

    const followBtn = document.getElementById("artist-follow-btn");
    followBtn.addEventListener("click", async () => {
      if (!state.auth.authenticated) {
        showToast(t("sign_in_to_follow"), "info");
        return;
      }
      const next = !art.liked;
      try {
        const res = await ipc("toggle_artist_like", { artist_id: art.id, like: next });
        art.liked = res.liked;
        if (res.liked) state.likedArtistIds.add(art.id);
        else state.likedArtistIds.delete(art.id);
        followBtn.classList.toggle("following", art.liked);
        followBtn.textContent = art.liked ? t("following") : t("follow");
      } catch (err) {
        showToast(err.message, "error");
      }
    });

    els.content.querySelectorAll(".tab-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        a.tab = btn.dataset.atab;
        els.content.querySelectorAll(".tab-btn").forEach((b) => {
          b.classList.toggle("active", b.dataset.atab === a.tab);
        });
        renderArtistTabBody();
      });
    });

    renderArtistTabBody();
  }

  async function renderArtistTabBody() {
    clearPagination();
    const a = state.activeArtist;
    const host = document.getElementById("artist-tab-body");
    if (!a || !host) return;
    const aid = a.data.artist.id;

    if (a.tab === "popular") {
      host.innerHTML = renderTracksHTML(a.data.popular_tracks || []);
      bindTrackListEvents(host, a.data.popular_tracks || []);
    } else if (a.tab === "tracks") {
      if (!a.tracksPage) {
        host.innerHTML = `<div class="skeleton-list">${Array(6).fill('<div class="skeleton-row"></div>').join("")}</div>`;
        try {
          const page = await ipc("get_artist_tracks", { artist_id: aid, page: 0 });
          if (state.activeArtist !== a) return;
          a.tracksPage = page;
        } catch (e) {
          showToast(e.message, "error");
          return;
        }
      }
      if (a.tab === "tracks" && a.tracksPage) {
        host.innerHTML = renderTracksHTML(a.tracksPage.items);
        bindTrackListEvents(host, a.tracksPage.items);
        setupPagination({
          cmd: "get_artist_tracks",
          hasMore: a.tracksPage.has_more,
          nextPage: a.tracksPage.next_page,
          extraPayload: { artist_id: aid },
          kind: "tracks",
          hostEl: host,
          targetPageObj: a.tracksPage,
        });
      }
    } else if (a.tab === "albums") {
      if (!a.albumsPage) {
        host.innerHTML = `<div class="skeleton-list">${Array(4).fill('<div class="skeleton-row"></div>').join("")}</div>`;
        try {
          const page = await ipc("get_artist_albums", { artist_id: aid, page: 0 });
          if (state.activeArtist !== a) return;
          a.albumsPage = page;
        } catch (e) {
          showToast(e.message, "error");
          return;
        }
      }
      if (a.tab === "albums" && a.albumsPage) {
        if (!a.albumsPage.items.length) {
          host.innerHTML = `<div class="empty-state"><div class="empty-title">${esc(t("empty_title"))}</div></div>`;
          return;
        }
        state.activeAlbums = a.albumsPage.items;
        host.innerHTML = renderAlbumGridHTML(a.albumsPage.items);
        bindAlbumCards(host);
        setupPagination({
          cmd: "get_artist_albums",
          hasMore: a.albumsPage.has_more,
          nextPage: a.albumsPage.next_page,
          extraPayload: { artist_id: aid },
          kind: "albums",
          hostEl: host,
          targetPageObj: a.albumsPage,
        });
      }
    } else if (a.tab === "similar") {
      const sim = a.data.similar_artists || [];
      if (!sim.length) {
        host.innerHTML = `<div class="empty-state"><div class="empty-title">${esc(t("empty_title"))}</div></div>`;
        return;
      }
      host.innerHTML = renderArtistGridHTML(sim);
      bindArtistCards(host);
    }
  }

  // --- Track Detail & Lyrics View ---
  async function openTrackDetail(trackOrId, pushHistory = true, forceRefresh = false) {
    const trackId = typeof trackOrId === "string" ? trackOrId : trackOrId && trackOrId.id;
    if (!trackId) return;
    const reqSeq = ++state.viewReqSeq;
    if (state.fullscreen.open) {
      closeFullscreen();
    }
    clearPagination();
    if (pushHistory && !(state.view === "track_detail" && state.activeTrackDetail && state.activeTrackDetail.trackId === trackId)) {
      pushCurrentRoute();
    }
    state.view = "track_detail";
    state.activePlaylistArgs = null;
    state.activeAlbumId = null;
    state.activeArtist = null;
    state.activeTrackDetail = { trackId, data: null, activeLineIdx: -1 };
    els.backBtn.classList.remove("hidden");
    els.viewTitle.textContent =
      typeof trackOrId === "object" && trackOrId && trackOrId.title ? trackOrId.title : t("track_info");
    setNavActive(null);
    els.content.scrollTop = 0;

    if (!forceRefresh && state.cache.trackDetails.has(trackId)) {
      state.activeTrackDetail.data = state.cache.trackDetails.get(trackId);
      renderTrackDetail();
      return;
    }

    renderSkeleton();
    try {
      const detail = await ipc("get_track_detail", { track_id: trackId });
      if (reqSeq !== state.viewReqSeq) {
        return;
      }
      detail.track.liked = detail.track.liked || state.likedIds.has(detail.track.id);
      cacheSet(state.cache.trackDetails, trackId, detail);
      if (detail.lyrics) cacheSet(state.cache.lyrics, trackId, detail.lyrics);
      state.activeTrackDetail.data = detail;
      renderTrackDetail();
    } catch (e) {
      showToast(e.message, "error");
    }
  }

  function copyTextToClipboard(text) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      return navigator.clipboard.writeText(text).catch(() => fallbackCopy(text));
    }
    fallbackCopy(text);
    return Promise.resolve();
  }

  function fallbackCopy(text) {
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    try {
      document.execCommand("copy");
    } catch {}
    ta.remove();
  }

  function renderTrackDetail() {
    const td = state.activeTrackDetail;
    if (!td || !td.data) return;
    const d = td.data;
    const tr = d.track;
    tr.liked = tr.liked || state.likedIds.has(tr.id);
    els.viewTitle.textContent = tr.title;

    const isCurrent = state.player.track && state.player.track.id === tr.id;
    const isPlayingThis = isCurrent && state.player.is_playing;
    const coverUrl = d.cover_hd_url || artSrcHd(tr.artwork_url);
    const safeAccent = safeHexColor(d.accent_color);
    const glowStyle = safeAccent
      ? `background: radial-gradient(circle at 12% 24%, ${safeAccent}30, transparent 58%), var(--bg-elev);`
      : "";

    const explicit = tr.content_warning === "explicit" ? `<span class="badge-explicit">E</span>` : "";

    const artistsHtml =
      d.artists && d.artists.length
        ? `<div class="track-artist-chips">${d.artists
            .map(
              (a) => `
              <button class="artist-chip" data-artist-id="${a.id}" type="button">
                <img src="${esc(artSrc(a.avatar_url))}" alt="" />
                <span>${esc(a.name)}</span>
              </button>`
            )
            .join("")}</div>`
        : `<div class="detail-sub">${esc(tr.artist)}</div>`;

    const albumSubParts = [];
    if (d.album) {
      albumSubParts.push(`<span class="album-link" id="td-album-hero-link" data-album-id="${d.album.id}">${esc(d.album.title)}</span>`);
    }
    if (d.year) albumSubParts.push(esc(String(d.year)));
    albumSubParts.push(fmtTime(tr.duration_ms / 1000));

    // Lyrics Card Body
    const lyr = d.lyrics;
    let lyricsBodyHtml = "";
    let lyricsBadgeHtml = "";
    let lyricsCopyBtn = "";

    if (lyr && lyr.lines && lyr.lines.length > 0) {
      if (lyr.is_synced) {
        lyricsBadgeHtml = `<span class="lyrics-badge">${esc(t("lyrics_sync"))}</span>`;
      }
      lyricsCopyBtn = `<button id="td-copy-lyrics" class="btn-ghost" type="button" style="padding:5px 12px;font-size:11.5px">${esc(t("lyrics_copy"))}</button>`;
      const linesHtml = lyr.lines
        .map((line, i) => {
          if (!line.text || !line.text.trim()) {
            return `<div class="lyric-line empty-gap" data-lidx="${i}"></div>`;
          }
          const syncedCls = lyr.is_synced && line.time_ms != null ? "synced" : "";
          const timeAttr = line.time_ms != null ? `data-time-ms="${line.time_ms}"` : "";
          return `<div class="lyric-line ${syncedCls}" data-lidx="${i}" ${timeAttr}>${esc(line.text)}</div>`;
        })
        .join("");

      const credits = [];
      if (lyr.writers && lyr.writers.length) {
        credits.push(`<div>${esc(t("lyrics_writers"))}: ${esc(lyr.writers.join(", "))}</div>`);
      }
      if (lyr.source) {
        credits.push(`<div>${esc(t("lyrics_source"))}: ${esc(lyr.source)}</div>`);
      }
      lyricsBodyHtml = `
        <div id="td-lyrics-scroll" class="lyrics-scroll">${linesHtml}</div>
        ${credits.length ? `<div class="lyrics-credits">${credits.join("")}</div>` : ""}
      `;
    } else if (lyr && lyr.needs_auth) {
      lyricsBodyHtml = `
        <div class="lyrics-empty">
          <div>${esc(t("lyrics_need_login"))}</div>
          <button id="td-lyrics-login" class="btn-primary" type="button">${esc(t("sign_in"))}</button>
        </div>
      `;
    } else {
      lyricsBodyHtml = `<div class="lyrics-empty">${esc(t("lyrics_empty"))}</div>`;
    }

    // Metadata KV Rows
    const metaRows = [];
    if (d.album) {
      metaRows.push([
        t("meta_album"),
        `<span class="album-link" data-album-id="${d.album.id}">${esc(d.album.title)}</span>`,
      ]);
    }
    if (d.release_date) {
      metaRows.push([t("meta_release"), esc(d.release_date)]);
    } else if (d.year) {
      metaRows.push([t("meta_year"), esc(String(d.year))]);
    }
    if (d.genre) {
      metaRows.push([t("meta_genre"), esc(formatGenre(d.genre))]);
    }
    const labelStr = (d.labels && d.labels.length ? d.labels.join(", ") : d.major) || "";
    if (labelStr) {
      metaRows.push([t("meta_label"), esc(labelStr)]);
    }
    metaRows.push([t("meta_duration"), fmtTime(tr.duration_ms / 1000)]);
    if (d.track_position) {
      const posStr = d.album_track_count
        ? `#${d.track_position} ${t("of_word")} ${d.album_track_count}`
        : `#${d.track_position}`;
      metaRows.push([t("meta_position"), esc(posStr)]);
    }
    if (d.chart_position) {
      const chartVal = d.chart_listeners
        ? `#${d.chart_position} · ${fmtCount(d.chart_listeners)} ${t("meta_listeners")}`
        : `#${d.chart_position}`;
      metaRows.push([t("meta_chart"), esc(chartVal)]);
    }
    if (typeof d.loudness_lufs === "number") {
      metaRows.push([t("meta_loudness"), `${d.loudness_lufs.toFixed(1)} LUFS`]);
    }
    if (isCurrent && (state.player.bitrate_kbps > 0 || state.player.is_preview)) {
      const qStr = state.player.is_preview ? "30s preview" : `${state.player.bitrate_kbps} kbps`;
      metaRows.push([t("meta_quality"), esc(qStr)]);
    }

    const metaHtml = metaRows
      .map(([k, v]) => `<div class="meta-kv"><span class="meta-k">${esc(k)}</span><span class="meta-v">${v}</span></div>`)
      .join("");

    const similarHtml =
      d.similar_tracks && d.similar_tracks.length
        ? `<div class="section-block"><div class="section-heading">${esc(t("similar_tracks"))}</div><div id="td-similar-tracks">${renderTracksHTML(
            d.similar_tracks
          )}</div></div>`
        : "";

    els.content.innerHTML = `
      <div class="track-detail-hero" style="${glowStyle}">
        <div id="td-cover-wrap" class="track-detail-cover-wrap" title="${esc(t("expand_fullscreen"))}">
          <img class="track-detail-cover" src="${esc(artSrc(coverUrl))}" alt="" />
        </div>
        <div class="detail-meta" style="flex:1">
          <span class="detail-kicker">${esc(t("track"))}</span>
          <div class="track-title-line" style="gap:10px">
            <h2 class="detail-title">${esc(tr.title)}</h2>
            ${explicit}
          </div>
          ${artistsHtml}
          <div class="detail-sub" style="margin-top:4px">${albumSubParts.join(' <span class="sep-dot">·</span> ')}</div>
          <div class="detail-actions">
            <button id="td-play-btn" class="btn-primary" type="button">${esc(isPlayingThis ? t("pause") : t("play_all"))}</button>
            <button id="td-like-btn" class="icon-btn like-btn ${tr.liked ? "liked" : ""}" type="button" title="${esc(t("like"))}" style="border:1px solid var(--border-strong);border-radius:99px;width:36px;height:36px">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                <path d="M12 20.4l-1.3-1.2C5.4 14.5 2.5 11.8 2.5 8.4 2.5 5.6 4.7 3.5 7.4 3.5c1.6 0 3.1.8 4.6 2.1 1.5-1.3 3-2.1 4.6-2.1 2.7 0 4.9 2.1 4.9 4.9 0 3.4-2.9 6.1-8.2 10.8L12 20.4z"></path>
              </svg>
            </button>
            <button id="td-dislike-btn" class="icon-btn dislike-btn ${tr.disliked || state.dislikedIds.has(tr.id) ? "disliked" : ""}" type="button" title="${esc(tr.disliked || state.dislikedIds.has(tr.id) ? t("undislike") : t("dislike"))}" style="border:1px solid var(--border-strong);border-radius:99px;width:36px;height:36px">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                <path d="M10 15v4a3 3 0 0 0 3 3l4-9V2H5.72a2 2 0 0 0-2 1.7l-1.38 9a2 2 0 0 0 2 2.3H10z"></path>
                <path d="M17 2h2.67A2.31 2.31 0 0 1 22 4v7a2.31 2.31 0 0 1-2.33 2H17"></path>
              </svg>
            </button>
            <button id="td-queue-btn" class="btn-ghost" type="button">${esc(t("add_queue"))}</button>
            <button id="td-wave-btn" class="btn-ghost" type="button">${esc(t("wave_by_track"))}</button>
            <button id="td-full-btn" class="btn-ghost" type="button">${esc(t("expand_fullscreen"))}</button>
          </div>
        </div>
      </div>

      <div class="track-detail-grid">
        <div class="detail-card">
          <div class="detail-card-head">
            <div class="detail-card-title">
              <span>${esc(t("lyrics"))}</span>
              ${lyricsBadgeHtml}
            </div>
            ${lyricsCopyBtn}
          </div>
          ${lyricsBodyHtml}
        </div>

        <div class="detail-card">
          <div class="detail-card-head">
            <div class="detail-card-title"><span>${esc(t("track_info"))}</span></div>
          </div>
          <div class="meta-kv-list">${metaHtml}</div>
        </div>
      </div>

      ${similarHtml}
    `;

    els.content.querySelectorAll(".artist-chip").forEach((chip) => {
      chip.addEventListener("click", () => {
        const aid = Number(chip.dataset.artistId);
        if (aid > 0) openArtist(aid, true);
      });
    });

    els.content.querySelectorAll(".track-detail-hero .album-link, .meta-kv-list .album-link").forEach((link) => {
      link.addEventListener("click", () => {
        const albid = Number(link.dataset.albumId);
        if (albid > 0) openAlbum(albid, true);
      });
    });

    const playThisTrack = async () => {
      if (state.player.track && state.player.track.id === tr.id) {
        await ipc("toggle_play");
      } else {
        const queueTracks = [tr, ...(d.similar_tracks || [])];
        state.playbackSource = null;
        await ipc("play_queue", { tracks: queueTracks, index: 0 });
      }
    };

    document.getElementById("td-play-btn").addEventListener("click", () => {
      playThisTrack().catch((e) => showToast(e.message, "error"));
    });

    const openTrackInFullscreen = async () => {
      if (!state.player.track || state.player.track.id !== tr.id) {
        const queueTracks = [tr, ...(d.similar_tracks || [])];
        state.playbackSource = null;
        await ipc("play_queue", { tracks: queueTracks, index: 0 });
      }
      openFullscreen();
    };

    document.getElementById("td-cover-wrap").addEventListener("click", () => {
      openTrackInFullscreen().catch((e) => showToast(e.message, "error"));
    });
    document.getElementById("td-full-btn").addEventListener("click", () => {
      openTrackInFullscreen().catch((e) => showToast(e.message, "error"));
    });

    document.getElementById("td-like-btn").addEventListener("click", () => {
      toggleTrackLike(tr);
    });
    document.getElementById("td-dislike-btn").addEventListener("click", () => {
      toggleTrackDislike(tr);
    });

    document.getElementById("td-queue-btn").addEventListener("click", () => {
      ipc("add_to_queue", tr).catch((err) => showToast(err.message, "error"));
    });
    document.getElementById("td-wave-btn").addEventListener("click", () => {
      startWaveStation(`track:${tr.id}`, tr.title);
    });
    animateContentIn();

    const copyBtn = document.getElementById("td-copy-lyrics");
    if (copyBtn && lyr && lyr.full_text) {
      copyBtn.addEventListener("click", () => {
        copyTextToClipboard(lyr.full_text).then(() => showToast(t("lyrics_copied"), "success"));
      });
    }

    const loginLyrBtn = document.getElementById("td-lyrics-login");
    if (loginLyrBtn) {
      loginLyrBtn.addEventListener("click", openYandexLogin);
    }

    const scrollHost = document.getElementById("td-lyrics-scroll");
    if (scrollHost && lyr && lyr.is_synced) {
      scrollHost.querySelectorAll(".lyric-line.synced").forEach((lineEl) => {
        lineEl.addEventListener("click", async () => {
          const ms = Number(lineEl.dataset.timeMs);
          if (!Number.isFinite(ms)) return;
          if (!state.player.track || state.player.track.id !== tr.id) {
            state.playbackSource = null;
            await ipc("play_queue", { tracks: [tr, ...(d.similar_tracks || [])], index: 0 });
            setTimeout(() => ipc("seek", { secs: ms / 1000 }).catch(() => {}), 350);
          } else {
            ipc("seek", { secs: ms / 1000 }).catch(() => {});
          }
        });
      });
    }

    const simHost = document.getElementById("td-similar-tracks");
    if (simHost && d.similar_tracks && d.similar_tracks.length) {
      bindTrackListEvents(simHost, d.similar_tracks);
    }

    td.activeLineIdx = -1;
    updateActiveLyricsHighlight();
  }

  function updateTrackDetailPlaybackUI() {
    if (state.view !== "track_detail" || !state.activeTrackDetail || !state.activeTrackDetail.data) return;
    const tr = state.activeTrackDetail.data.track;
    const isPlayingThis = !!(state.player.track && state.player.track.id === tr.id && state.player.is_playing);
    const playBtn = document.getElementById("td-play-btn");
    if (playBtn) playBtn.textContent = isPlayingThis ? t("pause") : t("play_all");
    const likeBtn = document.getElementById("td-like-btn");
    if (likeBtn) likeBtn.classList.toggle("liked", !!(tr.liked || state.likedIds.has(tr.id)));
    const dislikeBtn = document.getElementById("td-dislike-btn");
    if (dislikeBtn) {
      const isDis = !!(tr.disliked || state.dislikedIds.has(tr.id));
      dislikeBtn.classList.toggle("disliked", isDis);
      dislikeBtn.title = isDis ? t("undislike") : t("dislike");
    }
  }

  function findActiveLyricIndex(lines, posMs) {
    let active = -1;
    for (let i = 0; i < lines.length; i++) {
      const tm = lines[i].time_ms;
      if (tm != null && tm <= posMs + 180) {
        if (lines[i].text && lines[i].text.trim()) active = i;
      } else if (tm != null && tm > posMs + 180) {
        break;
      }
    }
    return active;
  }

  function scrollChildToCenter(container, el) {
    if (!container || !el) return;
    const targetTop = el.offsetTop - container.clientHeight / 2 + el.offsetHeight / 2;
    container.scrollTo({ top: Math.max(0, targetTop), behavior: "smooth" });
  }

  function updateActiveLyricsHighlight() {
    const p = state.player;
    const curTr = p.track;
    if (!curTr) return;
    const posMs = (p.position_secs || 0) * 1000;

    // 1. Track Detail synced lyrics
    if (
      state.view === "track_detail" &&
      state.activeTrackDetail &&
      state.activeTrackDetail.data &&
      state.activeTrackDetail.data.track.id === curTr.id
    ) {
      const lyr = state.activeTrackDetail.data.lyrics;
      if (lyr && lyr.is_synced && lyr.lines && lyr.lines.length) {
        const nextIdx = findActiveLyricIndex(lyr.lines, posMs);
        if (nextIdx !== state.activeTrackDetail.activeLineIdx) {
          state.activeTrackDetail.activeLineIdx = nextIdx;
          const host = document.getElementById("td-lyrics-scroll");
          if (host) {
            host.querySelectorAll(".lyric-line").forEach((el) => {
              const idx = Number(el.dataset.lidx);
              el.classList.toggle("active", idx === nextIdx);
            });
            const activeEl = host.querySelector(`.lyric-line[data-lidx="${nextIdx}"]`);
            scrollChildToCenter(host, activeEl);
          }
        }
      }
    }

    // 2. Fullscreen synced lyrics
    if (
      state.fullscreen.open &&
      state.fullscreen.showLyrics &&
      state.fullscreen.lyricsTrackId === curTr.id &&
      state.fullscreen.lyrics &&
      state.fullscreen.lyrics.is_synced
    ) {
      const lines = state.fullscreen.lyrics.lines || [];
      const nextIdx = findActiveLyricIndex(lines, posMs);
      if (nextIdx !== state.fullscreen.activeLineIdx) {
        state.fullscreen.activeLineIdx = nextIdx;
        els.fsLyricsBody.querySelectorAll(".fs-lyric-line").forEach((el) => {
          const idx = Number(el.dataset.lidx);
          el.classList.toggle("active", idx === nextIdx);
          el.classList.toggle("passed", nextIdx >= 0 && idx < nextIdx);
        });
        const activeEl = els.fsLyricsBody.querySelector(`.fs-lyric-line[data-lidx="${nextIdx}"]`);
        scrollChildToCenter(els.fsLyricsBody, activeEl);
      }
    }
  }

  // --- Fullscreen Now Playing Mode ---
  function syncWinFullscreenIcon() {
    els.fsIcoEnter.classList.toggle("hidden", state.fullscreen.winFullscreen);
    els.fsIcoExit.classList.toggle("hidden", !state.fullscreen.winFullscreen);
    els.fsBtnWinfull.classList.toggle("active", state.fullscreen.winFullscreen);
  }

  function syncLyricsBtnState() {
    els.btnLyrics.classList.toggle("active", state.fullscreen.open && state.fullscreen.showLyrics);
  }

  function openFullscreen(withLyrics = false) {
    if (!state.player.track) return;
    closeArtistPicker();
    if (typeof withLyrics === "boolean") {
      state.fullscreen.showLyrics = withLyrics;
    }
    state.fullscreen.open = true;
    els.fsOverlay.classList.add("open");
    els.fsOverlay.setAttribute("aria-hidden", "false");
    els.fsOverlay.scrollTop = 0;
    syncLyricsBtnState();
    renderFullscreen(true);
  }

  function closeFullscreen() {
    if (!state.fullscreen.open) return;
    closeArtistPicker();
    state.fullscreen.open = false;
    els.fsOverlay.classList.remove("open");
    els.fsOverlay.setAttribute("aria-hidden", "true");
    syncLyricsBtnState();
    if (state.fullscreen.winFullscreen) {
      ipc("set_window_fullscreen", { fullscreen: false }).catch(() => {});
    }
  }

  const scrubDrag = { main: false, fs: false };

  function renderFullscreen(trackChanged = false) {
    const p = state.player;
    const tr = p.track;
    if (!tr) {
      closeFullscreen();
      return;
    }

    const hdUrl = artSrcHd(tr.artwork_url);
    if (els.fsCover.src !== hdUrl) {
      els.fsCover.src = hdUrl;
      els.fsBg.style.backgroundImage = `url("${safeCssUrl(hdUrl)}")`;
    }
    els.fsCoverWrap.classList.toggle("paused", !p.is_playing);

    els.fsContext.textContent = p.wave_mode
      ? p.wave_title
        ? `${t("wave_title")} · ${p.wave_title}`
        : t("wave_title")
      : t("now_playing");
    els.fsTitle.textContent = tr.title;
    els.fsArtist.textContent = tr.artist;
    const hasAnyArtist = (tr.artists && tr.artists.length > 0) || !!tr.artist_id;
    els.fsArtist.classList.toggle("artist-link", hasAnyArtist);

    if (tr.album_id && tr.album_title) {
      els.fsAlbum.textContent = tr.album_title;
      els.fsAlbum.classList.add("album-link");
      els.fsAlbum.classList.remove("hidden");
      els.fsAlbumSep.classList.remove("hidden");
    } else {
      els.fsAlbum.classList.add("hidden");
      els.fsAlbumSep.classList.add("hidden");
    }

    if (!state.settings.show_bitrate_badge) {
      els.fsBadge.classList.add("hidden");
    } else if (p.is_preview) {
      els.fsBadge.textContent = "30s";
      els.fsBadge.classList.remove("hidden");
    } else if (p.bitrate_kbps > 0) {
      els.fsBadge.textContent = `${p.bitrate_kbps}k`;
      els.fsBadge.classList.remove("hidden");
    } else {
      els.fsBadge.classList.add("hidden");
    }

    els.fsIcoPlay.classList.toggle("hidden", p.is_playing);
    els.fsIcoPause.classList.toggle("hidden", !p.is_playing);
    els.fsIcoVol.classList.toggle("hidden", p.muted || p.volume === 0);
    els.fsIcoMute.classList.toggle("hidden", !(p.muted || p.volume === 0));
    const effVol = p.muted ? 0 : p.volume;
    if (document.activeElement !== els.fsVolumeSlider) {
      els.fsVolumeSlider.value = String(effVol);
    }
    els.fsVolumePct.textContent = `${Math.round(effVol * 100)}%`;
    els.fsBtnWave.classList.toggle("active", !!(p.wave_mode && p.wave_station === `track:${tr.id}`));
    els.fsBtnShuffle.classList.toggle("active", p.shuffle);
    els.fsBtnRepeat.classList.toggle("active", p.repeat_mode !== "off");
    els.fsRepeatOneDot.classList.toggle("hidden", p.repeat_mode !== "one");
    els.fsBtnLike.classList.toggle("liked", !!(tr.liked || state.likedIds.has(tr.id)));
    const fsDisliked = !!(tr.disliked || state.dislikedIds.has(tr.id));
    els.fsBtnDislike.classList.toggle("disliked", fsDisliked);
    els.fsBtnDislike.title = fsDisliked ? t("undislike") : t("dislike");

    if (!scrubDrag.fs) {
      els.fsTimeElapsed.textContent = fmtTime(p.position_secs);
      els.fsTimeTotal.textContent = fmtTime(p.duration_secs);
      const pct = p.duration_secs > 0 ? Math.min(100, Math.max(0, (p.position_secs / p.duration_secs) * 100)) : 0;
      els.fsScrubFill.style.width = `${pct}%`;
      els.fsScrubThumb.style.left = `${pct}%`;
    }

    const showLyr = state.fullscreen.showLyrics;
    els.fsBtnLyrics.classList.toggle("active", showLyr);
    els.fsLyricsPanel.classList.toggle("hidden", !showLyr);
    els.fsBody.classList.toggle("with-lyrics", showLyr);
    syncWinFullscreenIcon();
    syncLyricsBtnState();

    if (showLyr && (trackChanged || state.fullscreen.lyricsTrackId !== tr.id)) {
      loadFullscreenLyrics(tr.id, false);
    }
  }

  async function loadFullscreenLyrics(trackId, forceRefresh = false) {
    state.fullscreen.lyricsTrackId = trackId;
    state.fullscreen.activeLineIdx = -1;

    if (!forceRefresh && state.cache.lyrics.has(trackId)) {
      state.fullscreen.lyrics = state.cache.lyrics.get(trackId);
      state.fullscreen.loadingLyrics = false;
      renderFullscreenLyricsBody();
      return;
    }

    state.fullscreen.lyrics = null;
    state.fullscreen.loadingLyrics = true;
    els.fsLyricsSyncBadge.classList.add("hidden");
    els.fsLyricsBody.innerHTML = `<div class="lyrics-empty">${esc(t("lyrics_loading"))}</div>`;

    try {
      const lyr = await ipc("get_track_lyrics", { track_id: trackId });
      if (state.fullscreen.lyricsTrackId !== trackId) return;
      cacheSet(state.cache.lyrics, trackId, lyr);
      state.fullscreen.lyrics = lyr;
      state.fullscreen.loadingLyrics = false;
      renderFullscreenLyricsBody();
    } catch {
      if (state.fullscreen.lyricsTrackId !== trackId) return;
      state.fullscreen.loadingLyrics = false;
      els.fsLyricsBody.innerHTML = `<div class="lyrics-empty">${esc(t("lyrics_empty"))}</div>`;
    }
  }

  function renderFullscreenLyricsBody() {
    const lyr = state.fullscreen.lyrics;
    if (!lyr || !lyr.lines || !lyr.lines.length) {
      els.fsLyricsSyncBadge.classList.add("hidden");
      if (lyr && lyr.needs_auth) {
        els.fsLyricsBody.innerHTML = `
          <div class="lyrics-empty">
            <div>${esc(t("lyrics_need_login"))}</div>
            <button id="fs-lyrics-login" class="btn-primary" type="button">${esc(t("sign_in"))}</button>
          </div>`;
        const btn = document.getElementById("fs-lyrics-login");
        if (btn) btn.addEventListener("click", () => { closeFullscreen(); openYandexLogin(); });
      } else {
        els.fsLyricsBody.innerHTML = `<div class="lyrics-empty">${esc(t("lyrics_empty"))}</div>`;
      }
      return;
    }

    els.fsLyricsSyncBadge.classList.toggle("hidden", !lyr.is_synced);
    els.fsLyricsBody.innerHTML = lyr.lines
      .map((line, i) => {
        if (!line.text || !line.text.trim()) {
          return `<div class="lyric-line empty-gap" data-lidx="${i}"></div>`;
        }
        const cls = lyr.is_synced && line.time_ms != null ? "fs-lyric-line synced" : "fs-lyric-line plain";
        const timeAttr = line.time_ms != null ? `data-time-ms="${line.time_ms}"` : "";
        return `<div class="${cls}" data-lidx="${i}" ${timeAttr}>${esc(line.text)}</div>`;
      })
      .join("");

    if (lyr.is_synced) {
      els.fsLyricsBody.querySelectorAll(".fs-lyric-line.synced").forEach((el) => {
        el.addEventListener("click", () => {
          const ms = Number(el.dataset.timeMs);
          if (Number.isFinite(ms)) ipc("seek", { secs: ms / 1000 }).catch(() => {});
        });
      });
    }

    state.fullscreen.activeLineIdx = -1;
    updateActiveLyricsHighlight();
  }

  // --- Fast Progress-Only Tick Update (Zero Full-DOM Thrash) ---
  function renderProgressOnly() {
    const p = state.player;
    const pct = p.duration_secs > 0 ? Math.min(100, Math.max(0, (p.position_secs / p.duration_secs) * 100)) : 0;
    if (!scrubDrag.main) {
      els.timeElapsed.textContent = fmtTime(p.position_secs);
      els.timeTotal.textContent = fmtTime(p.duration_secs);
      els.scrubFill.style.width = `${pct}%`;
      els.scrubThumb.style.left = `${pct}%`;
    }
    if (state.fullscreen.open && !scrubDrag.fs) {
      els.fsTimeElapsed.textContent = fmtTime(p.position_secs);
      els.fsTimeTotal.textContent = fmtTime(p.duration_secs);
      els.fsScrubFill.style.width = `${pct}%`;
      els.fsScrubThumb.style.left = `${pct}%`;
    }
    if (state.miniMode) {
      els.miniTimeElapsed.textContent = fmtTime(p.position_secs);
      els.miniTimeTotal.textContent = fmtTime(p.duration_secs);
      els.miniScrubFill.style.width = `${pct}%`;
    }
  }

  function renderMiniPlayer() {
    const p = state.player;
    const tr = p.track;
    if (tr) {
      const nextArt = artSrc(tr.artwork_url);
      if (els.miniArt.src !== nextArt) els.miniArt.src = nextArt;
      els.miniTitle.textContent = tr.title;
      els.miniArtist.textContent = tr.artist;
      els.miniLike.classList.toggle("liked", !!(tr.liked || state.likedIds.has(tr.id)));
      els.miniDislike.classList.toggle("disliked", !!(tr.disliked || state.dislikedIds.has(tr.id)));
    } else {
      els.miniArt.src = ART_FALLBACK;
      els.miniTitle.textContent = t("nothing_playing");
      els.miniArtist.textContent = "Onda";
      els.miniLike.classList.remove("liked");
      els.miniDislike.classList.remove("disliked");
    }
    els.miniIcoPlay.classList.toggle("hidden", p.is_playing);
    els.miniIcoPause.classList.toggle("hidden", !p.is_playing);
    const pct = p.duration_secs > 0 ? Math.min(100, Math.max(0, (p.position_secs / p.duration_secs) * 100)) : 0;
    els.miniTimeElapsed.textContent = fmtTime(p.position_secs);
    els.miniTimeTotal.textContent = fmtTime(p.duration_secs);
    els.miniScrubFill.style.width = `${pct}%`;
  }

  // --- Player Bar ---
  function renderPlayer() {
    const p = state.player;
    const tr = p.track;

    if (p.error && p.error !== state.lastErrorShown) {
      state.lastErrorShown = p.error;
      showToast(p.error, "error");
    } else if (!p.error) {
      state.lastErrorShown = null;
    }

    if (tr) {
      els.npArtWrap.classList.remove("empty");
      els.npArtWrap.title = t("expand_fullscreen");
      const nextArt = artSrc(tr.artwork_url);
      if (els.npArt.src !== nextArt) els.npArt.src = nextArt;
      els.npTitle.textContent = tr.title;
      els.npTitle.classList.add("track-link");
      els.npTitle.title = t("track_info_tip");
      els.npArtist.textContent = tr.artist;
      els.npArtist.classList.toggle("artist-link", (tr.artists && tr.artists.length > 0) || !!tr.artist_id);
      if (!state.settings.show_bitrate_badge) {
        els.npBadge.classList.add("hidden");
      } else if (p.is_preview) {
        els.npBadge.textContent = "30s";
        els.npBadge.classList.remove("hidden");
      } else if (p.bitrate_kbps > 0) {
        els.npBadge.textContent = `${p.bitrate_kbps}k`;
        els.npBadge.classList.remove("hidden");
      } else {
        els.npBadge.classList.add("hidden");
      }
      els.npLike.classList.remove("hidden");
      els.npLike.classList.toggle("liked", !!(tr.liked || state.likedIds.has(tr.id)));
      const npDisliked = !!(tr.disliked || state.dislikedIds.has(tr.id));
      els.npDislike.classList.remove("hidden");
      els.npDislike.classList.toggle("disliked", npDisliked);
      els.npDislike.title = npDisliked ? t("undislike") : t("dislike");
    } else {
      els.npArtWrap.classList.add("empty");
      els.npArtWrap.title = "";
      els.npTitle.textContent = t("nothing_playing");
      els.npTitle.classList.remove("track-link");
      els.npTitle.title = "";
      els.npArtist.textContent = t("pick_track");
      els.npArtist.classList.remove("artist-link");
      els.npBadge.classList.add("hidden");
      els.npLike.classList.add("hidden");
      els.npDislike.classList.add("hidden");
    }

    els.npSpinner.classList.toggle("hidden", !p.is_loading);
    els.icoPlay.classList.toggle("hidden", p.is_playing);
    els.icoPause.classList.toggle("hidden", !p.is_playing);

    els.btnShuffle.classList.toggle("active", p.shuffle);
    els.btnRepeat.classList.toggle("active", p.repeat_mode !== "off");
    els.repeatOneDot.classList.toggle("hidden", p.repeat_mode !== "one");

    els.icoVol.classList.toggle("hidden", p.muted || p.volume === 0);
    els.icoMute.classList.toggle("hidden", !(p.muted || p.volume === 0));
    if (document.activeElement !== els.volumeSlider) {
      els.volumeSlider.value = String(p.muted ? 0 : p.volume);
    }

    if (!scrubDrag.main) {
      els.timeElapsed.textContent = fmtTime(p.position_secs);
      els.timeTotal.textContent = fmtTime(p.duration_secs);
      const pct = p.duration_secs > 0 ? Math.min(100, Math.max(0, (p.position_secs / p.duration_secs) * 100)) : 0;
      els.scrubFill.style.width = `${pct}%`;
      els.scrubThumb.style.left = `${pct}%`;
    }
    renderSleepBadge();
    if (state.miniMode) renderMiniPlayer();
  }

  function renderQueue() {
    const { queue, current_index, wave_mode, autoplay_start_index } = state.player;
    if (!queue || !queue.length) {
      els.queueList.innerHTML = `<div class="empty-state" style="padding:36px 12px"><div class="empty-desc">${esc(t("queue_empty"))}</div></div>`;
      return;
    }

    els.queueList.innerHTML = queue
      .map((tr, idx) => {
        const divider =
          !wave_mode && autoplay_start_index != null && idx === autoplay_start_index
            ? `<div class="queue-divider">${esc(t("queue_autoplay_divider"))}</div>`
            : "";
        return `
          ${divider}
          <div class="queue-item ${idx === current_index ? "current" : ""}" data-qidx="${idx}" draggable="true">
            <span class="queue-drag-handle" aria-hidden="true">
              <svg viewBox="0 0 24 24" fill="currentColor"><circle cx="9" cy="6" r="1.5"></circle><circle cx="15" cy="6" r="1.5"></circle><circle cx="9" cy="12" r="1.5"></circle><circle cx="15" cy="12" r="1.5"></circle><circle cx="9" cy="18" r="1.5"></circle><circle cx="15" cy="18" r="1.5"></circle></svg>
            </span>
            <img src="${esc(artSrc(tr.artwork_url))}" alt="" />
            <div class="queue-item-meta">
              <div class="queue-item-title">${esc(tr.title)}</div>
              <div class="queue-item-artist ${tr.artist_id || (tr.artists && tr.artists.length) ? "artist-link" : ""}" data-artist-id="${tr.artist_id || 0}">${esc(tr.artist)}</div>
            </div>
            <button class="queue-remove-btn" data-qremove="${idx}" type="button" title="${esc(t("close"))}">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"></line><line x1="6" y1="6" x2="18" y2="18"></line></svg>
            </button>
            <span class="track-dur">${fmtTime(tr.duration_ms / 1000)}</span>
          </div>
        `;
      })
      .join("");

    let dragFromIdx = null;
    els.queueList.querySelectorAll(".queue-item").forEach((el) => {
      el.addEventListener("dragstart", (e) => {
        dragFromIdx = Number(el.dataset.qidx);
        el.classList.add("dragging");
        if (e.dataTransfer) {
          e.dataTransfer.effectAllowed = "move";
          e.dataTransfer.setData("text/plain", String(dragFromIdx));
        }
      });
      el.addEventListener("dragend", () => {
        el.classList.remove("dragging");
        els.queueList.querySelectorAll(".drag-over").forEach((x) => x.classList.remove("drag-over"));
        dragFromIdx = null;
      });
      el.addEventListener("dragover", (e) => {
        e.preventDefault();
        if (dragFromIdx !== null && Number(el.dataset.qidx) !== dragFromIdx) {
          el.classList.add("drag-over");
        }
      });
      el.addEventListener("dragleave", () => {
        el.classList.remove("drag-over");
      });
      el.addEventListener("drop", (e) => {
        e.preventDefault();
        el.classList.remove("drag-over");
        const toIdx = Number(el.dataset.qidx);
        if (dragFromIdx !== null && Number.isFinite(toIdx) && dragFromIdx !== toIdx) {
          ipc("move_queue_item", { from: dragFromIdx, to: toIdx }).catch(() => {});
        }
      });

      el.addEventListener("click", (e) => {
        const rmBtn = e.target.closest("[data-qremove]");
        if (rmBtn) {
          e.stopPropagation();
          ipc("remove_from_queue", { index: Number(rmBtn.dataset.qremove) }).catch(() => {});
          return;
        }
        const qidx = Number(el.dataset.qidx);
        const tr = queue[qidx];
        const artistEl = e.target.closest(".artist-link");
        if (artistEl && tr) {
          e.stopPropagation();
          openArtistOrPicker(tr, artistEl);
          return;
        }
        ipc("play_index", { index: qidx });
      });
    });
  }

  // --- Wire Events ---
  els.content.addEventListener(
    "scroll",
    () => {
      closeAllPopovers();
      maybeLoadMoreOnScroll();
    },
    { passive: true }
  );

  document.addEventListener("pointerdown", (e) => {
    if (!els.artistPicker.classList.contains("hidden") && !els.artistPicker.contains(e.target)) {
      closeArtistPicker();
    }
    if (!els.trackMenu.classList.contains("hidden") && !els.trackMenu.contains(e.target)) {
      closeTrackMenu();
    }
    if (
      !els.sleepMenu.classList.contains("hidden") &&
      !els.sleepMenu.contains(e.target) &&
      !els.btnSleep.contains(e.target)
    ) {
      closeSleepMenu();
    }
  });

  els.modalBackdrop.addEventListener("click", (e) => {
    if (e.target === els.modalBackdrop) closeModal();
  });

  els.btnSleep.addEventListener("click", (e) => {
    e.stopPropagation();
    openSleepTimerMenu(els.btnSleep);
  });

  els.btnMini.addEventListener("click", () => {
    ipc("set_mini_mode", { enabled: !state.miniMode }).catch(() => {});
  });
  els.miniExpand.addEventListener("click", () => {
    ipc("set_mini_mode", { enabled: false }).catch(() => {});
  });
  els.miniPlay.addEventListener("click", () => ipc("toggle_play"));
  els.miniPrev.addEventListener("click", () => ipc("prev"));
  els.miniNext.addEventListener("click", () => ipc("next"));
  els.miniLike.addEventListener("click", () => toggleTrackLike(state.player.track));
  els.miniDislike.addEventListener("click", () => toggleTrackDislike(state.player.track));
  els.miniScrubWrap.addEventListener("click", (e) => {
    if (!state.player.track || state.player.duration_secs <= 0) return;
    const rect = els.miniScrubWrap.getBoundingClientRect();
    const ratio = Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width));
    ipc("seek", { secs: ratio * state.player.duration_secs }).catch(() => {});
  });

  els.queueClear.addEventListener("click", () => {
    ipc("clear_queue")
      .then(() => showToast(t("queue_cleared"), "info"))
      .catch(() => {});
  });

  els.navItems.forEach((btn) => {
    btn.addEventListener("click", () => {
      const target = btn.dataset.view;
      if (state.view === target) {
        if (els.content.scrollTop > 0) {
          els.content.scrollTo({ top: 0, behavior: "smooth" });
        }
        return;
      }
      loadView(target);
    });
  });

  [els.themeDark, els.themeLight].forEach((btn) => {
    btn.addEventListener("click", () => {
      const next = btn.dataset.themeVal;
      if (next === state.settings.theme) return;
      updateSetting({ theme: next });
    });
  });

  [els.langRu, els.langEn].forEach((btn) => {
    btn.addEventListener("click", () => {
      const next = btn.dataset.lang;
      if (next === state.lang) return;
      state.settings.language = next;
      applyLanguage(next, true);
      ipc("set_language", { language: next }).catch(() => {});
    });
  });

  els.backBtn.addEventListener("click", navigateBack);

  els.refreshBtn.addEventListener("click", async () => {
    els.refreshBtn.classList.add("spinning");
    try {
      if (state.auth.authenticated) {
        await ipc("sync_now");
      }
      state.cache.home = null;
      if (state.view === "artist_profile" && state.activeArtist) {
        await openArtist(state.activeArtist.data.artist.id, false, state.activeArtist.tab);
      } else if (state.view === "track_detail" && state.activeTrackDetail) {
        await openTrackDetail(state.activeTrackDetail.trackId, false, true);
      } else if (state.view === "playlist_detail" && state.activePlaylistArgs) {
        await openPlaylist(state.activePlaylistArgs.owner_uid, state.activePlaylistArgs.kind, false);
      } else if (state.view === "album_detail" && state.activeAlbumId) {
        await openAlbum(state.activeAlbumId, false);
      } else {
        await loadView(state.view, true);
      }
      if (state.auth.authenticated) {
        showToast(t("synced_toast"), "success");
      }
    } finally {
      setTimeout(() => els.refreshBtn.classList.remove("spinning"), 350);
    }
  });

  let searchTimer = null;
  els.globalSearch.addEventListener("input", () => {
    state.searchQuery = els.globalSearch.value;
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => {
      if (state.searchQuery.trim().length > 0) {
        if (state.view !== "search") {
          state.view = "search";
          state.navStack = [];
          setNavActive("search");
          els.backBtn.classList.add("hidden");
        }
        loadSearchView();
      }
    }, 340);
  });

  els.globalSearch.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      clearTimeout(searchTimer);
      state.searchQuery = els.globalSearch.value;
      state.view = "search";
      state.navStack = [];
      setNavActive("search");
      els.backBtn.classList.add("hidden");
      loadSearchView();
    }
  });

  els.npArtWrap.addEventListener("click", () => {
    if (state.player.track) openFullscreen(false);
  });

  els.npTitle.addEventListener("click", () => {
    const tr = state.player.track;
    if (tr) openTrackDetail(tr, true);
  });

  els.npArtist.addEventListener("click", (e) => {
    e.stopPropagation();
    const tr = state.player.track;
    if (tr) openArtistOrPicker(tr, els.npArtist);
  });

  els.btnLyrics.addEventListener("click", () => {
    if (!state.player.track) return;
    if (state.fullscreen.open && state.fullscreen.showLyrics) {
      closeFullscreen();
    } else {
      openFullscreen(true);
    }
  });

  // Fullscreen Now Playing Controls
  els.fsBtnClose.addEventListener("click", closeFullscreen);
  els.fsBtnWinfull.addEventListener("click", () => {
    ipc("set_window_fullscreen", { fullscreen: !state.fullscreen.winFullscreen }).catch(() => {});
  });
  els.fsBtnLyrics.addEventListener("click", () => {
    state.fullscreen.showLyrics = !state.fullscreen.showLyrics;
    renderFullscreen(false);
    if (state.fullscreen.showLyrics && state.player.track) {
      loadFullscreenLyrics(state.player.track.id, false);
    }
  });
  els.fsBtnInfo.addEventListener("click", () => {
    const tr = state.player.track;
    if (tr) openTrackDetail(tr, true);
  });
  els.fsTitle.addEventListener("click", () => {
    const tr = state.player.track;
    if (tr) openTrackDetail(tr, true);
  });
  els.fsArtist.addEventListener("click", (e) => {
    e.stopPropagation();
    const tr = state.player.track;
    if (tr) openArtistOrPicker(tr, els.fsArtist, closeFullscreen);
  });
  els.fsAlbum.addEventListener("click", () => {
    const tr = state.player.track;
    if (tr && tr.album_id) {
      closeFullscreen();
      openAlbum(tr.album_id, true);
    }
  });

  els.fsBtnWave.addEventListener("click", () => {
    const tr = state.player.track;
    if (tr) startWaveStation(`track:${tr.id}`, tr.title);
  });
  els.fsBtnMute.addEventListener("click", () => ipc("toggle_mute"));
  els.fsVolumeSlider.addEventListener("input", () => {
    const v = Number(els.fsVolumeSlider.value);
    els.fsVolumePct.textContent = `${Math.round(v * 100)}%`;
    ipc("set_volume", { volume: v });
  });
  els.fsVolumeRow.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      const delta = e.deltaY < 0 ? 0.05 : -0.05;
      const base = state.player.muted ? 0 : state.player.volume;
      const next = Math.min(1, Math.max(0, Math.round((base + delta) * 100) / 100));
      els.fsVolumeSlider.value = String(next);
      els.fsVolumePct.textContent = `${Math.round(next * 100)}%`;
      ipc("set_volume", { volume: next });
    },
    { passive: false }
  );
  els.fsBtnPlay.addEventListener("click", () => ipc("toggle_play"));
  els.fsBtnNext.addEventListener("click", () => ipc("next"));
  els.fsBtnPrev.addEventListener("click", () => ipc("prev"));
  els.fsBtnShuffle.addEventListener("click", () => ipc("toggle_shuffle"));
  els.fsBtnRepeat.addEventListener("click", () => ipc("cycle_repeat"));
  els.fsBtnLike.addEventListener("click", () => els.npLike.click());
  els.fsBtnDislike.addEventListener("click", () => els.npDislike.click());

  function bindInteractiveScrubber({ key, wrap, hover, fill, thumb, tooltip, timeElapsed }) {
    let lastRatio = 0;

    const computeRatio = (clientX) => {
      const rect = wrap.getBoundingClientRect();
      if (rect.width <= 0) return 0;
      return Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
    };

    const previewRatio = (ratio) => {
      hover.style.width = `${ratio * 100}%`;
      if (state.player.duration_secs > 0) {
        tooltip.textContent = fmtTime(ratio * state.player.duration_secs);
        tooltip.style.left = `${ratio * 100}%`;
        tooltip.classList.remove("hidden");
      }
      if (scrubDrag[key]) {
        fill.style.width = `${ratio * 100}%`;
        thumb.style.left = `${ratio * 100}%`;
        if (state.player.duration_secs > 0) {
          timeElapsed.textContent = fmtTime(ratio * state.player.duration_secs);
        }
      }
    };

    wrap.addEventListener("pointerdown", (e) => {
      if (e.button !== 0 || !state.player.track || state.player.duration_secs <= 0) return;
      e.preventDefault();
      scrubDrag[key] = true;
      wrap.classList.add("dragging");
      wrap.setPointerCapture(e.pointerId);
      lastRatio = computeRatio(e.clientX);
      previewRatio(lastRatio);
    });

    wrap.addEventListener("pointermove", (e) => {
      const ratio = computeRatio(e.clientX);
      if (scrubDrag[key]) lastRatio = ratio;
      previewRatio(ratio);
    });

    const finishDrag = (e, commit) => {
      if (!scrubDrag[key]) return;
      scrubDrag[key] = false;
      wrap.classList.remove("dragging");
      if (wrap.hasPointerCapture(e.pointerId)) {
        wrap.releasePointerCapture(e.pointerId);
      }
      hover.style.width = "0%";
      tooltip.classList.add("hidden");
      if (commit && state.player.track && state.player.duration_secs > 0) {
        ipc("seek", { secs: lastRatio * state.player.duration_secs });
      }
    };

    wrap.addEventListener("pointerup", (e) => finishDrag(e, true));
    wrap.addEventListener("pointercancel", (e) => finishDrag(e, false));
    wrap.addEventListener("pointerleave", () => {
      if (!scrubDrag[key]) {
        hover.style.width = "0%";
        tooltip.classList.add("hidden");
      }
    });
  }

  bindInteractiveScrubber({
    key: "fs",
    wrap: els.fsScrubWrap,
    hover: els.fsScrubHover,
    fill: els.fsScrubFill,
    thumb: els.fsScrubThumb,
    tooltip: els.fsScrubTooltip,
    timeElapsed: els.fsTimeElapsed,
  });

  bindInteractiveScrubber({
    key: "main",
    wrap: els.scrubWrap,
    hover: els.scrubHover,
    fill: els.scrubFill,
    thumb: els.scrubThumb,
    tooltip: els.scrubTooltip,
    timeElapsed: els.timeElapsed,
  });

  els.btnPlay.addEventListener("click", () => ipc("toggle_play"));
  els.btnNext.addEventListener("click", () => ipc("next"));
  els.btnPrev.addEventListener("click", () => ipc("prev"));
  els.btnShuffle.addEventListener("click", () => ipc("toggle_shuffle"));
  els.btnRepeat.addEventListener("click", () => ipc("cycle_repeat"));
  els.btnMute.addEventListener("click", () => ipc("toggle_mute"));

  els.npLike.addEventListener("click", () => {
    toggleTrackLike(state.player.track);
  });

  els.npDislike.addEventListener("click", () => {
    toggleTrackDislike(state.player.track);
  });

  els.volumeSlider.addEventListener("input", () => {
    ipc("set_volume", { volume: Number(els.volumeSlider.value) });
  });

  els.btnQueue.addEventListener("click", () => {
    const willOpen = !els.queueDrawer.classList.contains("open");
    els.queueDrawer.classList.toggle("open", willOpen);
    els.queueDrawer.setAttribute("aria-hidden", willOpen ? "false" : "true");
    els.btnQueue.classList.toggle("active", willOpen);
    if (willOpen) renderQueue();
  });

  els.queueClose.addEventListener("click", () => {
    els.queueDrawer.classList.remove("open");
    els.queueDrawer.setAttribute("aria-hidden", "true");
    els.btnQueue.classList.remove("active");
  });

  // Keyboard Shortcuts
  window.addEventListener("keydown", (e) => {
    const tag = document.activeElement && document.activeElement.tagName;
    const typing = tag === "INPUT" || tag === "TEXTAREA";

    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      if (state.miniMode) return;
      els.globalSearch.focus();
      els.globalSearch.select();
      return;
    }

    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "m") {
      e.preventDefault();
      ipc("set_mini_mode", { enabled: !state.miniMode }).catch(() => {});
      return;
    }

    if (typing) {
      if (e.key === "Escape") {
        if (!els.modalBackdrop.classList.contains("hidden")) closeModal();
        else document.activeElement.blur();
      }
      return;
    }

    if (e.key === "Escape") {
      if (!els.modalBackdrop.classList.contains("hidden")) {
        e.preventDefault();
        closeModal();
      } else if (
        !els.artistPicker.classList.contains("hidden") ||
        !els.trackMenu.classList.contains("hidden") ||
        !els.sleepMenu.classList.contains("hidden")
      ) {
        e.preventDefault();
        closeAllPopovers();
      } else if (state.fullscreen.open) {
        e.preventDefault();
        closeFullscreen();
      } else if (els.queueDrawer.classList.contains("open")) {
        els.queueDrawer.classList.remove("open");
        els.queueDrawer.setAttribute("aria-hidden", "true");
        els.btnQueue.classList.remove("active");
      }
      return;
    }

    if (e.key === "F11") {
      e.preventDefault();
      ipc("set_window_fullscreen", { fullscreen: !state.fullscreen.winFullscreen }).catch(() => {});
      return;
    }

    if (e.key === "/") {
      e.preventDefault();
      if (state.fullscreen.open) closeFullscreen();
      els.globalSearch.focus();
    } else if (e.code === "Space") {
      e.preventDefault();
      ipc("toggle_play");
    } else if (e.key.toLowerCase() === "f") {
      if (state.fullscreen.open) closeFullscreen();
      else if (state.player.track) openFullscreen(false);
    } else if (e.key.toLowerCase() === "l") {
      if (!state.player.track) return;
      if (!state.fullscreen.open) {
        openFullscreen(true);
      } else {
        state.fullscreen.showLyrics = !state.fullscreen.showLyrics;
        renderFullscreen(false);
        if (state.fullscreen.showLyrics && state.player.track) {
          loadFullscreenLyrics(state.player.track.id, false);
        }
      }
    } else if (e.key === "ArrowRight") {
      e.preventDefault();
      const step = Number(state.settings.seek_step_secs) || 5;
      if (e.shiftKey) ipc("next");
      else ipc("seek", { secs: state.player.position_secs + step });
    } else if (e.key === "ArrowLeft") {
      e.preventDefault();
      const step = Number(state.settings.seek_step_secs) || 5;
      if (e.shiftKey) ipc("prev");
      else ipc("seek", { secs: Math.max(0, state.player.position_secs - step) });
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      ipc("set_volume", { volume: Math.min(1, state.player.volume + 0.06) });
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      ipc("set_volume", { volume: Math.max(0, state.player.volume - 0.06) });
    } else if (e.key.toLowerCase() === "m") {
      ipc("toggle_mute");
    }
  });

  // --- Bootstrap ---
  async function init() {
    applyLanguage("en", false);
    try {
      const boot = await ipc("bootstrap");
      state.auth = {
        authenticated: !!boot.authenticated,
        user: boot.user || null,
        login_open: !!boot.login_open,
      };
      if (Array.isArray(boot.liked_ids)) state.likedIds = new Set(boot.liked_ids);
      if (Array.isArray(boot.disliked_ids)) state.dislikedIds = new Set(boot.disliked_ids);
      if (Array.isArray(boot.liked_artist_ids)) state.likedArtistIds = new Set(boot.liked_artist_ids);
      if (Array.isArray(boot.liked_album_ids)) state.likedAlbumIds = new Set(boot.liked_album_ids);
      if (Array.isArray(boot.audio_devices)) state.audioDevices = boot.audio_devices;
      if (boot.settings) {
        state.settings = { ...state.settings, ...boot.settings };
      }
      if (boot.player) {
        state.player = boot.player;
        lastPlayedTrackId = boot.player.track ? boot.player.track.id : null;
        lastWaveStructSig = waveStructSig(boot.player);
        lastWaveStationSig = waveStationSig(boot.player);
      }
      applyVisualSettings();
      applyLanguage(boot.language || "ru", false);
      renderSleepBadge();
      renderMiniPlayer();
    } catch (e) {
      showToast(e.message, "error");
    }
    loadView("home");
  }

  init();
})();
