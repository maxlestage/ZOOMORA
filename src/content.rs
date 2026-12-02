//! Everything the site says about ZOOMORA, in French, English and Spanish.

use crate::i18n::Tx;

pub const NAME: &str = "ZOOMORA";
pub const TAGLINE: &str = "Run fast. Explore more. Be ZOOMORA.";
pub const REPO: &str = "https://github.com/maxlestage/ZOOMORA";
pub const BRAND: &str = "#ff5fa2";
pub const NIGHT: &str = "#1b1036";

// ----- Interface ----------------------------------------------------------------------

pub mod ui {
    use crate::i18n::Tx;

    pub const META_TITLE: Tx = Tx(
        "ZOOMORA — Le jeu de course infini",
        "ZOOMORA — The endless runner",
        "ZOOMORA — El juego de carreras infinitas",
    );
    pub const META_DESC: Tx = Tx(
        "ZOOMORA, le jeu de course infinie sur iOS et Android : de petits héros adorables, huit mondes vivants, des bonus fous, des poursuites de boss et une progression riche.",
        "ZOOMORA, the endless runner for iOS and Android: adorable little heroes, eight living worlds, wild power-ups, boss chases and a rich progression.",
        "ZOOMORA, el juego de carreras infinitas para iOS y Android: pequeños héroes adorables, ocho mundos vivos, potenciadores locos, persecuciones de jefes y una progresión rica.",
    );
    pub const SKIP: Tx = Tx("Aller au contenu", "Skip to content", "Ir al contenido");
    pub const MENU: Tx = Tx("Menu", "Menu", "Menú");
    pub const LANGUAGE: Tx = Tx("Langue", "Language", "Idioma");
    pub const PLAY_NOW: Tx = Tx("Jouer à la démo", "Play the demo", "Jugar la demo");
    pub const DISCOVER: Tx = Tx(
        "Découvrir le jeu",
        "Discover the game",
        "Descubrir el juego",
    );
    pub const SOON: Tx = Tx("Bientôt", "Coming soon", "Próximamente");
    pub const APP_STORE: Tx = Tx("Sur l’App Store", "On the App Store", "En el App Store");
    pub const GOOGLE_PLAY: Tx = Tx("Sur Google Play", "On Google Play", "En Google Play");
    pub const INSTALL: Tx = Tx("Installer l’app", "Install the app", "Instalar la app");
    pub const INSTALL_IOS: Tx = Tx(
        "Sur iPhone : Partager → « Sur l’écran d’accueil »",
        "On iPhone: Share → “Add to Home Screen”",
        "En iPhone: Compartir → «Añadir a pantalla de inicio»",
    );
    pub const BACK_TOP: Tx = Tx("Revenir en haut", "Back to top", "Volver arriba");
    pub const SCROLL: Tx = Tx("Défiler", "Scroll", "Desliza");
    pub const LEARN_MORE: Tx = Tx("En savoir plus", "Learn more", "Saber más");
    pub const ALL_HEROES: Tx = Tx("Tous les héros", "All the heroes", "Todos los héroes");
    pub const ALL_WORLDS: Tx = Tx("Tous les mondes", "All the worlds", "Todos los mundos");
    pub const ROTATE: [Tx; 3] = [
        Tx("Cours vite.", "Run fast.", "Corre rápido."),
        Tx("Explore plus.", "Explore more.", "Explora más."),
        Tx("Sois ZOOMORA.", "Be ZOOMORA.", "Sé ZOOMORA."),
    ];
    pub const HERO_EYEBROW: Tx = Tx(
        "Jeu mobile arcade · iOS & Android",
        "Arcade mobile game · iOS & Android",
        "Juego arcade móvil · iOS y Android",
    );
    pub const HERO_LEAD: Tx = Tx(
        "Saute, glisse, esquive et accélère avec de petits héros adorables dans des mondes extraordinaires remplis d’obstacles, de trésors, de surprises et de secrets.",
        "Jump, slide, dodge and boost with adorable little heroes through extraordinary worlds full of obstacles, treasures, surprises and secrets.",
        "Salta, deslízate, esquiva y acelera con pequeños héroes adorables en mundos extraordinarios llenos de obstáculos, tesoros, sorpresas y secretos.",
    );
    pub const STATS: [(u32, Tx); 4] = [
        (
            8,
            Tx(
                "héros à collectionner",
                "heroes to collect",
                "héroes para coleccionar",
            ),
        ),
        (8, Tx("mondes vivants", "living worlds", "mundos vivos")),
        (12, Tx("bonus de course", "run power-ups", "potenciadores")),
        (7, Tx("modes de jeu", "game modes", "modos de juego")),
    ];
    pub const PILLARS_TITLE: Tx = Tx(
        "Facile à prendre en main, difficile à lâcher.",
        "Easy to pick up, hard to put down.",
        "Fácil de empezar, difícil de soltar.",
    );
    pub const PILLARS_LEAD: Tx = Tx(
        "ZOOMORA repose sur cinq piliers, pour qu’on ait toujours envie de faire « juste une dernière course ».",
        "ZOOMORA stands on five pillars, so you always want “just one more run”.",
        "ZOOMORA se apoya en cinco pilares, para que siempre quieras «solo una carrera más».",
    );
    pub const DEMO_EYEBROW: Tx = Tx("Démo jouable", "Playable demo", "Demo jugable");
    pub const DEMO_TITLE: Tx = Tx(
        "Essaie ZOOMORA tout de suite.",
        "Try ZOOMORA right now.",
        "Prueba ZOOMORA ahora mismo.",
    );
    pub const DEMO_LEAD: Tx = Tx(
        "Une version 2D miniature du jeu, écrite en Rust et compilée en WebAssembly. Glisse sur l’écran, ou utilise les flèches du clavier.",
        "A tiny 2D version of the game, written in Rust and compiled to WebAssembly. Swipe on the screen, or use the arrow keys.",
        "Una versión 2D en miniatura del juego, escrita en Rust y compilada a WebAssembly. Desliza en la pantalla o usa las flechas del teclado.",
    );
    pub const DEMO_START: Tx = Tx("Toucher pour courir", "Tap to run", "Toca para correr");
    pub const DEMO_AGAIN: Tx = Tx("Rejouer", "Play again", "Jugar otra vez");
    pub const DEMO_OVER: Tx = Tx("Oups ! Collision", "Oops! Crash", "¡Uy! Choque");
    pub const DEMO_SCORE: Tx = Tx("Score", "Score", "Puntos");
    pub const DEMO_COINS: Tx = Tx("Pièces", "Coins", "Monedas");
    pub const DEMO_BEST: Tx = Tx("Record", "Best", "Récord");
    pub const DEMO_HINT: Tx = Tx(
        "← → changer de voie · ↑ sauter · ↓ glisser",
        "← → change lane · ↑ jump · ↓ slide",
        "← → cambiar de carril · ↑ saltar · ↓ deslizarse",
    );
    pub const DEMO_HERO: Tx = Tx("Ton héros", "Your hero", "Tu héroe");
    pub const DEMO_CONTROLS: [Tx; 4] = [
        Tx("Gauche", "Left", "Izquierda"),
        Tx("Sauter", "Jump", "Saltar"),
        Tx("Glisser", "Slide", "Deslizar"),
        Tx("Droite", "Right", "Derecha"),
    ];
    pub const HEROES_TITLE: Tx = Tx(
        "Des héros qu’on a envie de regarder, même sans jouer.",
        "Heroes you want to watch, even when you are not playing.",
        "Héroes que dan ganas de mirar, incluso sin jugar.",
    );
    pub const HEROES_LEAD: Tx = Tx(
        "Formes rondes, silhouettes reconnaissables, expressions craquantes : chaque héros a sa propre personnalité et ses animations.",
        "Round shapes, recognizable silhouettes, irresistible expressions: every hero has a personality and animations of their own.",
        "Formas redondas, siluetas reconocibles, expresiones adorables: cada héroe tiene su personalidad y sus animaciones.",
    );
    pub const PICKER_TITLE: Tx = Tx("Le vestiaire", "The locker room", "El vestuario");
    pub const PICKER_LEAD: Tx = Tx(
        "Choisis un héros, puis une animation.",
        "Pick a hero, then an animation.",
        "Elige un héroe y luego una animación.",
    );
    pub const UNLOCK_AT: Tx = Tx("Niveau", "Level", "Nivel");
    pub const FREE: Tx = Tx(
        "Gratuit dès le départ",
        "Free from the start",
        "Gratis desde el inicio",
    );
    pub const WORLDS_TITLE: Tx = Tx(
        "Huit mondes, huit ambiances.",
        "Eight worlds, eight moods.",
        "Ocho mundos, ocho ambientes.",
    );
    pub const WORLDS_LEAD: Tx = Tx(
        "ZOOMORA ne se limite pas à courir dans une ville : chaque monde a son identité, sa musique, ses obstacles, ses secrets et ses collectibles.",
        "ZOOMORA is not just running through a city: every world has its identity, its music, its obstacles, its secrets and its collectibles.",
        "ZOOMORA no es solo correr por una ciudad: cada mundo tiene su identidad, su música, sus obstáculos, sus secretos y sus coleccionables.",
    );
    pub const BOSS: Tx = Tx("Boss", "Boss", "Jefe");
    pub const UNLOCK: Tx = Tx("Déblocage", "Unlock", "Desbloqueo");
    pub const EVENT_WORLD: Tx = Tx("Événement", "Event", "Evento");
    pub const BOSS_TITLE: Tx = Tx(
        "Cours. Le boss arrive.",
        "Run. The boss is coming.",
        "Corre. Llega el jefe.",
    );
    pub const BOSS_LEAD: Tx = Tx(
        "Les poursuites de boss sont la signature de ZOOMORA : le boss n’est pas une simple image derrière toi, il change le parcours.",
        "Boss chases are ZOOMORA’s signature: the boss is not just a picture behind you, it changes the track.",
        "Las persecuciones de jefes son la firma de ZOOMORA: el jefe no es una simple imagen detrás de ti, cambia el recorrido.",
    );
    pub const FEATURES_TITLE: Tx = Tx(
        "Dix idées que tu ne trouveras nulle part ailleurs.",
        "Ten ideas you will not find anywhere else.",
        "Diez ideas que no encontrarás en ningún otro sitio.",
    );
    pub const FEATURES_LEAD: Tx = Tx(
        "Ce qui donne à ZOOMORA une identité plus forte qu’un simple runner.",
        "What gives ZOOMORA a stronger identity than just another runner.",
        "Lo que da a ZOOMORA una identidad más fuerte que la de un simple runner.",
    );
    pub const CTA_TITLE: Tx = Tx(
        "Le monde de ZOOMORA n’attend que toi.",
        "The world of ZOOMORA is waiting for you.",
        "El mundo de ZOOMORA te está esperando.",
    );
    pub const CTA_LEAD: Tx = Tx(
        "Chaque course est une nouvelle occasion de battre ton record, de découvrir un secret ou de débloquer une récompense.",
        "Every run is a new chance to beat your record, find a secret or unlock a reward.",
        "Cada carrera es una nueva ocasión de batir tu récord, descubrir un secreto o desbloquear una recompensa.",
    );
    pub const NOT_FOUND_TITLE: Tx = Tx(
        "Ce chemin n’existe pas… encore.",
        "This path does not exist… yet.",
        "Este camino no existe… todavía.",
    );
    pub const NOT_FOUND_TEXT: Tx = Tx(
        "Même Zippy s’est perdu. Retourne sur la piste principale.",
        "Even Zippy got lost. Head back to the main track.",
        "Hasta Zippy se ha perdido. Vuelve a la pista principal.",
    );
    pub const BACK_HOME: Tx = Tx("Retour à l’accueil", "Back home", "Volver al inicio");
    pub const CHOOSE_LANG: Tx = Tx(
        "Choisis ta langue",
        "Choose your language",
        "Elige tu idioma",
    );
    pub const ANIMATIONS: Tx = Tx("Animations", "Animations", "Animaciones");
    pub const COMPANIONS: Tx = Tx("Compagnons", "Companions", "Compañeros");
}

// ----- Pillars ------------------------------------------------------------------------

pub struct Card {
    pub emoji: &'static str,
    pub title: Tx,
    pub text: Tx,
}

pub const PILLARS: [Card; 5] = [
    Card {
        emoji: "⚡",
        title: Tx(
            "Gameplay immédiat",
            "Instant gameplay",
            "Jugabilidad inmediata",
        ),
        text: Tx(
            "Tu joues en quelques secondes, avec quatre gestes.",
            "You are playing within seconds, with four gestures.",
            "Juegas en segundos, con cuatro gestos.",
        ),
    },
    Card {
        emoji: "🦊",
        title: Tx("Héros adorables", "Adorable heroes", "Héroes adorables"),
        text: Tx(
            "Collectionne-les et personnalise-les.",
            "Collect them and make them yours.",
            "Colecciónalos y personalízalos.",
        ),
    },
    Card {
        emoji: "🌈",
        title: Tx("Mondes immersifs", "Immersive worlds", "Mundos inmersivos"),
        text: Tx(
            "Toujours quelque chose à découvrir.",
            "Always something new to discover.",
            "Siempre algo por descubrir.",
        ),
    },
    Card {
        emoji: "📈",
        title: Tx("Vraie progression", "Real progression", "Progresión real"),
        text: Tx(
            "Débloque des héros, des mondes et des bonus.",
            "Unlock heroes, worlds and power-ups.",
            "Desbloquea héroes, mundos y potenciadores.",
        ),
    },
    Card {
        emoji: "🎉",
        title: Tx("Un jeu durable", "Built to last", "Un juego duradero"),
        text: Tx(
            "Défis, événements et nouveautés en continu.",
            "Challenges, events and new content all the time.",
            "Desafíos, eventos y novedades sin parar.",
        ),
    },
];

// ----- Heroes -------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Species {
    Fox,
    Rabbit,
    Panda,
    Monster,
    Cat,
    Night,
    Robot,
    Magic,
}

pub struct Hero {
    pub id: &'static str,
    pub name: &'static str,
    pub species: Species,
    pub kind: Tx,
    pub bio: Tx,
    /// Body, belly, accent.
    pub colors: (&'static str, &'static str, &'static str),
    pub level: u32,
    pub rarity: Tx,
}

const COMMON: Tx = Tx("Commun", "Common", "Común");
const RARE: Tx = Tx("Rare", "Rare", "Raro");
const EPIC: Tx = Tx("Épique", "Epic", "Épico");
const LEGENDARY: Tx = Tx("Légendaire", "Legendary", "Legendario");

impl Hero {
    /// The color that stands for the hero on a light background (the body, or the
    /// accent when the body is almost white, like Momo).
    pub fn tint(&self) -> &'static str {
        let hex = self.colors.0.trim_start_matches('#');
        let light = (0..3).all(|i| {
            u8::from_str_radix(hex.get(i * 2..i * 2 + 2).unwrap_or("00"), 16).unwrap_or(0) > 0xe8
        });
        if light { self.colors.2 } else { self.colors.0 }
    }
}

pub const HEROES: [Hero; 8] = [
    Hero {
        id: "zippy",
        name: "Zippy",
        species: Species::Fox,
        kind: Tx(
            "Petit renard rapide",
            "Speedy little fox",
            "Pequeño zorro veloz",
        ),
        bio: Tx(
            "Le premier héros de ZOOMORA. Toujours pressé, jamais fatigué, il connaît chaque raccourci de ZOOMORA CITY.",
            "ZOOMORA’s very first hero. Always in a hurry, never tired, he knows every shortcut of ZOOMORA CITY.",
            "El primer héroe de ZOOMORA. Siempre con prisa, nunca cansado, conoce cada atajo de ZOOMORA CITY.",
        ),
        colors: ("#ff8a3d", "#fff3e6", "#ffd23f"),
        level: 1,
        rarity: COMMON,
    },
    Hero {
        id: "bibi",
        name: "Bibi",
        species: Species::Rabbit,
        kind: Tx("Lapin très agile", "Super agile bunny", "Conejo muy ágil"),
        bio: Tx(
            "Ses grandes oreilles captent le moindre danger. Personne ne saute plus haut que Bibi.",
            "Her big ears pick up the slightest danger. Nobody jumps higher than Bibi.",
            "Sus grandes orejas captan el menor peligro. Nadie salta más alto que Bibi.",
        ),
        colors: ("#f7a8d8", "#fff0f8", "#ff5fa2"),
        level: 4,
        rarity: COMMON,
    },
    Hero {
        id: "momo",
        name: "Momo",
        species: Species::Panda,
        kind: Tx("Panda gourmand", "Hungry panda", "Panda glotón"),
        bio: Tx(
            "Il court surtout pour les gâteaux de SUGAR WORLD. Une glissade de Momo, c’est une avalanche de douceur.",
            "He mostly runs for the cakes of SUGAR WORLD. A Momo slide is an avalanche of sweetness.",
            "Corre sobre todo por los pasteles de SUGAR WORLD. Un deslizamiento de Momo es una avalancha de dulzura.",
        ),
        colors: ("#f8f8ff", "#ffffff", "#2b2440"),
        level: 6,
        rarity: COMMON,
    },
    Hero {
        id: "puff",
        name: "Puff",
        species: Species::Monster,
        kind: Tx(
            "Petit monstre rond",
            "Round little monster",
            "Pequeño monstruo redondo",
        ),
        bio: Tx(
            "Tout rond, tout doux, il rebondit sur les obstacles en riant. Ne le chatouille pas.",
            "All round and soft, he bounces off obstacles laughing. Do not tickle him.",
            "Redondo y suave, rebota en los obstáculos riendo. No le hagas cosquillas.",
        ),
        colors: ("#4fd8b0", "#d9fff2", "#2a9d8f"),
        level: 9,
        rarity: RARE,
    },
    Hero {
        id: "koko",
        name: "Koko",
        species: Species::Cat,
        kind: Tx("Chat aventurier", "Adventurous cat", "Gato aventurero"),
        bio: Tx(
            "Son écharpe rouge flotte derrière lui sur tous les toits du monde. Les passages secrets, c’est son truc.",
            "His red scarf flies behind him over every rooftop in the world. Secret passages are his thing.",
            "Su bufanda roja ondea detrás de él sobre todos los tejados del mundo. Los pasajes secretos son lo suyo.",
        ),
        colors: ("#ffc94d", "#fff6d8", "#e63946"),
        level: 12,
        rarity: RARE,
    },
    Hero {
        id: "nox",
        name: "Nox",
        species: Species::Night,
        kind: Tx("Créature nocturne", "Night creature", "Criatura nocturna"),
        bio: Tx(
            "Il ne sort qu’à la tombée de la nuit, et ses yeux éclairent les tunnels de SPOOKY TOWN.",
            "He only comes out at nightfall, and his eyes light up the tunnels of SPOOKY TOWN.",
            "Solo sale al anochecer, y sus ojos iluminan los túneles de SPOOKY TOWN.",
        ),
        colors: ("#5b4bdb", "#8f82ff", "#ffe66d"),
        level: 15,
        rarity: EPIC,
    },
    Hero {
        id: "tiko",
        name: "Tiko",
        species: Species::Robot,
        kind: Tx("Robot miniature", "Tiny robot", "Robot en miniatura"),
        bio: Tx(
            "Construit dans une station de GALAXY RUN, il calcule chaque saut au millimètre. Bip bip.",
            "Built in a GALAXY RUN space station, he computes every jump to the millimetre. Beep beep.",
            "Construido en una estación de GALAXY RUN, calcula cada salto al milímetro. Bip bip.",
        ),
        colors: ("#8fb8ff", "#e3eeff", "#00e5ff"),
        level: 18,
        rarity: EPIC,
    },
    Hero {
        id: "lumi",
        name: "Lumi",
        species: Species::Magic,
        kind: Tx("Créature magique", "Magical creature", "Criatura mágica"),
        bio: Tx(
            "Née d’un champignon lumineux de MYSTIC FOREST, elle laisse une traînée d’étoiles sur son passage.",
            "Born from a glowing mushroom of MYSTIC FOREST, she leaves a trail of stars behind her.",
            "Nacida de una seta luminosa de MYSTIC FOREST, deja una estela de estrellas a su paso.",
        ),
        colors: ("#c9a7ff", "#f4ecff", "#ffd6f5"),
        level: 25,
        rarity: LEGENDARY,
    },
];

pub const HERO_ANIMS: [(&str, &str, Tx); 6] = [
    ("idle", "😌", Tx("Repos", "Idle", "Reposo")),
    ("run", "🏃", Tx("Course", "Run", "Carrera")),
    ("jump", "⤴️", Tx("Saut", "Jump", "Salto")),
    ("slide", "🛷", Tx("Glissade", "Slide", "Deslizar")),
    ("fall", "💫", Tx("Chute", "Fall", "Caída")),
    ("win", "🏆", Tx("Victoire", "Victory", "Victoria")),
];

pub const HERO_HAS: [Tx; 10] = [
    Tx(
        "Une animation de course unique",
        "A unique run animation",
        "Una animación de carrera única",
    ),
    Tx(
        "Une animation de saut",
        "A jump animation",
        "Una animación de salto",
    ),
    Tx(
        "Une animation de glissade",
        "A slide animation",
        "Una animación de deslizamiento",
    ),
    Tx(
        "Une animation de chute",
        "A fall animation",
        "Una animación de caída",
    ),
    Tx(
        "Une animation de victoire",
        "A victory animation",
        "Una animación de victoria",
    ),
    Tx(
        "Une animation idle",
        "An idle animation",
        "Una animación en reposo",
    ),
    Tx(
        "Des expressions faciales",
        "Facial expressions",
        "Expresiones faciales",
    ),
    Tx("Des costumes", "Outfits", "Trajes"),
    Tx("Des accessoires", "Accessories", "Accesorios"),
    Tx("Des effets visuels", "Visual effects", "Efectos visuales"),
];

pub const SPECIAL_HEROES: Tx = Tx(
    "Des héros rares, légendaires et événementiels viendront s’ajouter à la collection, sans jamais rendre les personnages payants indispensables à la réussite.",
    "Rare, legendary and event heroes will join the collection, without ever making paid characters necessary to succeed.",
    "Héroes raros, legendarios y de evento se sumarán a la colección, sin que los personajes de pago sean nunca imprescindibles para ganar.",
);

pub const COMPANIONS: [(&str, Tx); 5] = [
    ("🐝", Tx("Bzz l’abeille", "Bzz the bee", "Bzz la abeja")),
    (
        "🐤",
        Tx("Piou le poussin", "Peep the chick", "Pío el pollito"),
    ),
    (
        "🦋",
        Tx(
            "Flutter le papillon",
            "Flutter the butterfly",
            "Flutter la mariposa",
        ),
    ),
    (
        "🐢",
        Tx("Turbo la tortue", "Turbo the turtle", "Turbo la tortuga"),
    ),
    (
        "👾",
        Tx(
            "Pixel le mini-alien",
            "Pixel the mini alien",
            "Pixel el mini alien",
        ),
    ),
];

// ----- Worlds -------------------------------------------------------------------------

pub struct World {
    pub id: &'static str,
    pub name: &'static str,
    pub emoji: &'static str,
    pub text: Tx,
    pub tags: [Tx; 4],
    pub boss: Option<Tx>,
    /// The level that unlocks it; `None`: seasonal and event world.
    pub level: Option<u32>,
}

pub const WORLDS: [World; 8] = [
    World {
        id: "city",
        name: "ZOOMORA CITY",
        emoji: "🏙️",
        text: Tx(
            "Une ville vivante : trains, rues, rooftops et néons qui clignotent toute la nuit.",
            "A living city: trains, streets, rooftops and neon lights blinking all night long.",
            "Una ciudad viva: trenes, calles, azoteas y neones que parpadean toda la noche.",
        ),
        tags: [
            Tx("Trains", "Trains", "Trenes"),
            Tx("Rooftops", "Rooftops", "Azoteas"),
            Tx("Néons", "Neon", "Neones"),
            Tx("Bus", "Buses", "Autobuses"),
        ],
        boss: Some(Tx("Un robot géant", "A giant robot", "Un robot gigante")),
        level: Some(1),
    },
    World {
        id: "sugar",
        name: "SUGAR WORLD",
        emoji: "🍭",
        text: Tx(
            "Chocolat, bonbons, gâteaux, plateformes en sucre et cascades de caramel.",
            "Chocolate, candy, cakes, sugar platforms and caramel waterfalls.",
            "Chocolate, caramelos, pasteles, plataformas de azúcar y cascadas de caramelo.",
        ),
        tags: [
            Tx("Bonbons", "Candy", "Caramelos"),
            Tx("Caramel", "Caramel", "Caramelo"),
            Tx("Gâteaux", "Cakes", "Pasteles"),
            Tx("Sucre", "Sugar", "Azúcar"),
        ],
        boss: None,
        level: None,
    },
    World {
        id: "forest",
        name: "MYSTIC FOREST",
        emoji: "🍄",
        text: Tx(
            "Forêt enchantée, champignons lumineux, racines géantes et créatures mystérieuses.",
            "An enchanted forest, glowing mushrooms, giant roots and mysterious creatures.",
            "Bosque encantado, setas luminosas, raíces gigantes y criaturas misteriosas.",
        ),
        tags: [
            Tx("Champignons", "Mushrooms", "Setas"),
            Tx("Racines", "Roots", "Raíces"),
            Tx("Lucioles", "Fireflies", "Luciérnagas"),
            Tx("Magie", "Magic", "Magia"),
        ],
        boss: Some(Tx("Un dragon", "A dragon", "Un dragón")),
        level: Some(5),
    },
    World {
        id: "snow",
        name: "SNOWY PEAKS",
        emoji: "🏔️",
        text: Tx(
            "Montagnes enneigées, avalanches, patinoires et glissades vertigineuses.",
            "Snowy mountains, avalanches, ice rinks and dizzying slides.",
            "Montañas nevadas, avalanchas, pistas de hielo y deslizamientos vertiginosos.",
        ),
        tags: [
            Tx("Avalanches", "Avalanches", "Avalanchas"),
            Tx("Patinoires", "Ice rinks", "Pistas de hielo"),
            Tx("Neige", "Snow", "Nieve"),
            Tx("Luges", "Sleds", "Trineos"),
        ],
        boss: Some(Tx(
            "Un bonhomme de neige géant",
            "A giant snowman",
            "Un muñeco de nieve gigante",
        )),
        level: Some(10),
    },
    World {
        id: "tropical",
        name: "TROPICAL BAY",
        emoji: "🏝️",
        text: Tx(
            "Palmiers, plage, bateaux, ponts suspendus et trésors enfouis.",
            "Palm trees, beaches, boats, rope bridges and buried treasure.",
            "Palmeras, playa, barcos, puentes colgantes y tesoros enterrados.",
        ),
        tags: [
            Tx("Plage", "Beach", "Playa"),
            Tx("Bateaux", "Boats", "Barcos"),
            Tx("Ponts", "Bridges", "Puentes"),
            Tx("Trésors", "Treasure", "Tesoros"),
        ],
        boss: None,
        level: Some(20),
    },
    World {
        id: "galaxy",
        name: "GALAXY RUN",
        emoji: "🪐",
        text: Tx(
            "Planètes, météorites, stations spatiales et gravité très spéciale.",
            "Planets, meteorites, space stations and very special gravity.",
            "Planetas, meteoritos, estaciones espaciales y una gravedad muy especial.",
        ),
        tags: [
            Tx("Planètes", "Planets", "Planetas"),
            Tx("Météorites", "Meteorites", "Meteoritos"),
            Tx("Gravité", "Gravity", "Gravedad"),
            Tx("Stations", "Stations", "Estaciones"),
        ],
        boss: Some(Tx("Un extraterrestre", "An alien", "Un extraterrestre")),
        level: Some(30),
    },
    World {
        id: "spooky",
        name: "SPOOKY TOWN",
        emoji: "🎃",
        text: Tx(
            "Fantômes, citrouilles, maisons mystérieuses et surprises à chaque virage.",
            "Ghosts, pumpkins, mysterious houses and surprises around every corner.",
            "Fantasmas, calabazas, casas misteriosas y sorpresas en cada curva.",
        ),
        tags: [
            Tx("Fantômes", "Ghosts", "Fantasmas"),
            Tx("Citrouilles", "Pumpkins", "Calabazas"),
            Tx("Manoirs", "Manors", "Mansiones"),
            Tx("Chauves-souris", "Bats", "Murciélagos"),
        ],
        boss: None,
        level: None,
    },
    World {
        id: "aqua",
        name: "AQUA DREAM",
        emoji: "🐠",
        text: Tx(
            "Coraux, bulles, poissons multicolores et chemins sous-marins.",
            "Coral, bubbles, colourful fish and underwater paths.",
            "Corales, burbujas, peces de colores y caminos submarinos.",
        ),
        tags: [
            Tx("Coraux", "Coral", "Corales"),
            Tx("Bulles", "Bubbles", "Burbujas"),
            Tx("Poissons", "Fish", "Peces"),
            Tx("Épaves", "Wrecks", "Naufragios"),
        ],
        boss: Some(Tx("Un requin", "A shark", "Un tiburón")),
        level: None,
    },
];

pub const WORLD_HAS: [Tx; 8] = [
    Tx(
        "Plusieurs variantes de parcours",
        "Several track variants",
        "Varias variantes de recorrido",
    ),
    Tx("Des raccourcis", "Shortcuts", "Atajos"),
    Tx(
        "Des passages secrets",
        "Secret passages",
        "Pasajes secretos",
    ),
    Tx(
        "Des éléments interactifs",
        "Interactive elements",
        "Elementos interactivos",
    ),
    Tx(
        "Des collectibles spécifiques",
        "Their own collectibles",
        "Coleccionables propios",
    ),
    Tx(
        "Des événements propres au monde",
        "World-specific events",
        "Eventos propios del mundo",
    ),
    Tx(
        "Des animations environnementales",
        "Environmental animations",
        "Animaciones del entorno",
    ),
    Tx(
        "Des musiques originales",
        "Original music",
        "Música original",
    ),
];

// ----- Gameplay -----------------------------------------------------------------------

pub const CONTROLS: [(&str, Tx, Tx); 6] = [
    (
        "⬅️",
        Tx("Gauche", "Left", "Izquierda"),
        Tx("Glisser à gauche", "Swipe left", "Deslizar a la izquierda"),
    ),
    (
        "➡️",
        Tx("Droite", "Right", "Derecha"),
        Tx("Glisser à droite", "Swipe right", "Deslizar a la derecha"),
    ),
    (
        "⬆️",
        Tx("Saut", "Jump", "Salto"),
        Tx("Glisser vers le haut", "Swipe up", "Deslizar hacia arriba"),
    ),
    (
        "⬇️",
        Tx("Glissade", "Slide", "Deslizamiento"),
        Tx("Glisser vers le bas", "Swipe down", "Deslizar hacia abajo"),
    ),
    (
        "💨",
        Tx("Dash", "Dash", "Dash"),
        Tx("Utiliser un bonus", "Use a power-up", "Usar un potenciador"),
    ),
    (
        "👆",
        Tx("Interactions", "Interactions", "Interacciones"),
        Tx(
            "Toucher des éléments",
            "Tap special elements",
            "Tocar elementos",
        ),
    ),
];

pub const OBSTACLES: [(&str, Tx); 10] = [
    (
        "🚆",
        Tx("Trains et wagons", "Trains and wagons", "Trenes y vagones"),
    ),
    (
        "🚌",
        Tx(
            "Camions, voitures et bus",
            "Trucks, cars and buses",
            "Camiones, coches y autobuses",
        ),
    ),
    (
        "🚧",
        Tx(
            "Barrières et murs",
            "Barriers and walls",
            "Barreras y muros",
        ),
    ),
    (
        "🕳️",
        Tx(
            "Trous et plateformes",
            "Holes and platforms",
            "Agujeros y plataformas",
        ),
    ),
    (
        "🔄",
        Tx(
            "Obstacles mobiles",
            "Moving obstacles",
            "Obstáculos móviles",
        ),
    ),
    (
        "🚪",
        Tx(
            "Portes qui se ferment",
            "Closing doors",
            "Puertas que se cierran",
        ),
    ),
    (
        "🔴",
        Tx(
            "Lasers et pièges futuristes",
            "Lasers and futuristic traps",
            "Láseres y trampas futuristas",
        ),
    ),
    (
        "🧩",
        Tx(
            "Obstacles combinés",
            "Combined obstacles",
            "Obstáculos combinados",
        ),
    ),
    (
        "🦌",
        Tx(
            "Animaux qui traversent",
            "Crossing animals",
            "Animales que cruzan",
        ),
    ),
    (
        "🏚️",
        Tx(
            "Structures qui s’effondrent",
            "Collapsing structures",
            "Estructuras que se derrumban",
        ),
    ),
];

pub const OBSTACLES_NOTE: Tx = Tx(
    "Les obstacles deviennent progressivement plus complexes, mais le jeu reste toujours lisible, fluide et fair-play.",
    "Obstacles get more complex over time, but the game always stays readable, smooth and fair.",
    "Los obstáculos se vuelven más complejos poco a poco, pero el juego siempre es legible, fluido y justo.",
);

pub const COLLECTIBLES: [(&str, Tx, Tx); 6] = [
    (
        "🪙",
        Tx("Pièces", "Coins", "Monedas"),
        Tx(
            "Acheter des objets et débloquer des héros",
            "Buy items and unlock heroes",
            "Comprar objetos y desbloquear héroes",
        ),
    ),
    (
        "⭐",
        Tx("Étoiles", "Stars", "Estrellas"),
        Tx(
            "Compléter les missions",
            "Complete missions",
            "Completar misiones",
        ),
    ),
    (
        "💎",
        Tx("Cristaux", "Crystals", "Cristales"),
        Tx("La ressource rare", "The rare resource", "El recurso raro"),
    ),
    (
        "🧩",
        Tx("Fragments", "Fragments", "Fragmentos"),
        Tx(
            "Construire ou débloquer des objets",
            "Build or unlock items",
            "Construir o desbloquear objetos",
        ),
    ),
    (
        "🎟️",
        Tx("Tickets", "Tickets", "Tickets"),
        Tx(
            "Participer aux événements",
            "Join events",
            "Participar en eventos",
        ),
    ),
    (
        "🏺",
        Tx("Objets de monde", "World items", "Objetos de mundo"),
        Tx(
            "Collectionner des souvenirs saisonniers",
            "Collect seasonal souvenirs",
            "Coleccionar recuerdos de temporada",
        ),
    ),
];

pub const BONUSES: [(&str, Tx, Tx); 12] = [
    (
        "🧲",
        Tx("Aimant", "Magnet", "Imán"),
        Tx(
            "Attire les pièces à proximité.",
            "Pulls nearby coins.",
            "Atrae las monedas cercanas.",
        ),
    ),
    (
        "🚀",
        Tx("Rocket Boost", "Rocket Boost", "Rocket Boost"),
        Tx(
            "Accélère et protège un court instant.",
            "Speeds up and protects for a moment.",
            "Acelera y protege un momento.",
        ),
    ),
    (
        "🫧",
        Tx("Bubble Shield", "Bubble Shield", "Bubble Shield"),
        Tx(
            "Protège contre un choc.",
            "Absorbs one hit.",
            "Protege de un choque.",
        ),
    ),
    (
        "🦘",
        Tx("Super Jump", "Super Jump", "Super Jump"),
        Tx(
            "Des sauts bien plus hauts.",
            "Much higher jumps.",
            "Saltos mucho más altos.",
        ),
    ),
    (
        "✖️",
        Tx("Coin Multiplier", "Coin Multiplier", "Coin Multiplier"),
        Tx(
            "Multiplie la collecte.",
            "Multiplies what you collect.",
            "Multiplica lo que recoges.",
        ),
    ),
    (
        "🛹",
        Tx("Hoverboard", "Hoverboard", "Hoverboard"),
        Tx(
            "Évite une collision.",
            "Saves you from one crash.",
            "Evita un choque.",
        ),
    ),
    (
        "🔥",
        Tx("Turbo Trail", "Turbo Trail", "Turbo Trail"),
        Tx(
            "Accélère et laisse une traînée.",
            "Speeds up and leaves a trail.",
            "Acelera y deja una estela.",
        ),
    ),
    (
        "🐜",
        Tx("Mini Mode", "Mini Mode", "Mini Mode"),
        Tx(
            "Ton héros devient minuscule.",
            "Your hero becomes tiny.",
            "Tu héroe se vuelve diminuto.",
        ),
    ),
    (
        "🦖",
        Tx("Mega Mode", "Mega Mode", "Mega Mode"),
        Tx(
            "Ton héros devient gigantesque.",
            "Your hero becomes huge.",
            "Tu héroe se vuelve gigante.",
        ),
    ),
    (
        "👻",
        Tx("Phase Dash", "Phase Dash", "Phase Dash"),
        Tx(
            "Traverse certains obstacles.",
            "Goes through some obstacles.",
            "Atraviesa algunos obstáculos.",
        ),
    ),
    (
        "🐌",
        Tx("Slow Motion", "Slow Motion", "Slow Motion"),
        Tx(
            "Ralentit les obstacles.",
            "Slows the obstacles down.",
            "Ralentiza los obstáculos.",
        ),
    ),
    (
        "⏫",
        Tx("Double Jump", "Double Jump", "Double Jump"),
        Tx(
            "Un second saut en plein vol.",
            "A second jump mid-air.",
            "Un segundo salto en el aire.",
        ),
    ),
];

pub const BONUS_NOTE: Tx = Tx(
    "Chaque bonus a des variantes visuelles et s’améliore dans un arbre de progression.",
    "Every power-up has visual variants and levels up in a progression tree.",
    "Cada potenciador tiene variantes visuales y mejora en un árbol de progresión.",
);

pub struct Mode {
    pub emoji: &'static str,
    pub name: &'static str,
    pub text: Tx,
}

pub const MODES: [Mode; 7] = [
    Mode {
        emoji: "♾️",
        name: "Endless",
        text: Tx(
            "Le mode principal : courir le plus longtemps possible et battre son record.",
            "The main mode: run as long as you can and beat your record.",
            "El modo principal: correr lo máximo posible y batir tu récord.",
        ),
    },
    Mode {
        emoji: "🎯",
        name: "Missions",
        text: Tx(
            "Des parcours avec des objectifs précis : 100 étoiles, 2 minutes, zéro saut…",
            "Tracks with precise goals: 100 stars, 2 minutes, no jumping…",
            "Recorridos con objetivos precisos: 100 estrellas, 2 minutos, sin saltar…",
        ),
    },
    Mode {
        emoji: "⚡",
        name: "Rush",
        text: Tx(
            "Plus rapide, plus intense, avec des obstacles plus rapprochés.",
            "Faster, more intense, with obstacles closer together.",
            "Más rápido, más intenso, con obstáculos más seguidos.",
        ),
    },
    Mode {
        emoji: "💰",
        name: "Treasure Run",
        text: Tx(
            "Un parcours conçu pour récupérer un maximum de trésors.",
            "A track built to grab as much treasure as possible.",
            "Un recorrido pensado para conseguir el máximo de tesoros.",
        ),
    },
    Mode {
        emoji: "👹",
        name: "Boss Chase",
        text: Tx(
            "Une créature géante te poursuit : échappe-lui !",
            "A giant creature is after you: get away!",
            "Una criatura gigante te persigue: ¡escapa!",
        ),
    },
    Mode {
        emoji: "⏱️",
        name: "Time Attack",
        text: Tx(
            "Un parcours avec un objectif chronométré.",
            "A track against the clock.",
            "Un recorrido contra el reloj.",
        ),
    },
    Mode {
        emoji: "📅",
        name: "Daily Challenge",
        text: Tx(
            "Le même défi pour tout le monde, chaque jour, avec son classement.",
            "The same challenge for everyone, every day, with its leaderboard.",
            "El mismo desafío para todos, cada día, con su clasificación.",
        ),
    },
];

pub const BOSS_ACTIONS: [(&str, Tx); 6] = [
    (
        "💥",
        Tx(
            "Détruit des obstacles",
            "Smashes obstacles",
            "Destruye obstáculos",
        ),
    ),
    (
        "🏗️",
        Tx(
            "Fait tomber des structures",
            "Brings structures down",
            "Derriba estructuras",
        ),
    ),
    (
        "☄️",
        Tx(
            "Envoie des projectiles",
            "Throws projectiles",
            "Lanza proyectiles",
        ),
    ),
    (
        "🔀",
        Tx("Modifie le chemin", "Changes the path", "Cambia el camino"),
    ),
    (
        "🏃",
        Tx(
            "Déclenche des fuites",
            "Triggers escape sequences",
            "Provoca huidas",
        ),
    ),
    (
        "🌉",
        Tx(
            "Crée des passages temporaires",
            "Opens temporary paths",
            "Crea pasos temporales",
        ),
    ),
];

pub const MISSIONS_DAILY: [Tx; 6] = [
    Tx(
        "Collecter 500 pièces",
        "Collect 500 coins",
        "Recoger 500 monedas",
    ),
    Tx("Réaliser 10 sauts", "Jump 10 times", "Saltar 10 veces"),
    Tx(
        "Utiliser 3 bonus",
        "Use 3 power-ups",
        "Usar 3 potenciadores",
    ),
    Tx(
        "Parcourir 2 000 mètres",
        "Run 2,000 metres",
        "Recorrer 2.000 metros",
    ),
    Tx(
        "Passer sous 20 obstacles",
        "Slide under 20 obstacles",
        "Pasar bajo 20 obstáculos",
    ),
    Tx(
        "3 courses sans collision",
        "3 runs without a crash",
        "3 carreras sin choques",
    ),
];

pub const MISSIONS_WEEKLY: [Tx; 6] = [
    Tx("Réaliser 15 courses", "Play 15 runs", "Hacer 15 carreras"),
    Tx(
        "Débloquer 3 costumes",
        "Unlock 3 outfits",
        "Desbloquear 3 trajes",
    ),
    Tx(
        "Collecter 10 000 pièces",
        "Collect 10,000 coins",
        "Recoger 10.000 monedas",
    ),
    Tx(
        "Atteindre une distance donnée",
        "Reach a given distance",
        "Alcanzar una distancia",
    ),
    Tx(
        "Finir une course dans un monde précis",
        "Finish a run in a given world",
        "Terminar en un mundo concreto",
    ),
    Tx(
        "Participer à un événement",
        "Join an event",
        "Participar en un evento",
    ),
];

pub const MISSIONS_NOTE: Tx = Tx(
    "Les missions n’obligent jamais à payer et se renouvellent avec une progression équilibrée.",
    "Missions never require paying and renew with a balanced progression.",
    "Las misiones nunca obligan a pagar y se renuevan con una progresión equilibrada.",
);

pub const LEVELS: [(u32, &str, Tx); 9] = [
    (
        1,
        "🦊",
        Tx(
            "Zippy et ZOOMORA CITY",
            "Zippy and ZOOMORA CITY",
            "Zippy y ZOOMORA CITY",
        ),
    ),
    (
        3,
        "👕",
        Tx("Première tenue", "First outfit", "Primer traje"),
    ),
    (
        5,
        "🍄",
        Tx("Mystic Forest", "Mystic Forest", "Mystic Forest"),
    ),
    (
        8,
        "🧲",
        Tx("Nouveau bonus", "New power-up", "Nuevo potenciador"),
    ),
    (10, "🏔️", Tx("Snowy Peaks", "Snowy Peaks", "Snowy Peaks")),
    (
        15,
        "🦇",
        Tx("Personnage rare", "Rare hero", "Personaje raro"),
    ),
    (20, "🏝️", Tx("Tropical Bay", "Tropical Bay", "Tropical Bay")),
    (
        25,
        "🎉",
        Tx("Événement spécial", "Special event", "Evento especial"),
    ),
    (30, "🪐", Tx("Galaxy Run", "Galaxy Run", "Galaxy Run")),
];

pub const PROGRESSION: [Tx; 10] = [
    Tx("Niveaux du joueur", "Player levels", "Niveles del jugador"),
    Tx(
        "Déblocage de mondes",
        "World unlocks",
        "Desbloqueo de mundos",
    ),
    Tx(
        "Collection de personnages",
        "Hero collection",
        "Colección de personajes",
    ),
    Tx(
        "Collection de costumes",
        "Outfit collection",
        "Colección de trajes",
    ),
    Tx(
        "Amélioration des bonus",
        "Power-up upgrades",
        "Mejora de potenciadores",
    ),
    Tx("Missions", "Missions", "Misiones"),
    Tx("Records", "Records", "Récords"),
    Tx("Trophées", "Trophies", "Trofeos"),
    Tx(
        "Collection de souvenirs",
        "Souvenir collection",
        "Colección de recuerdos",
    ),
    Tx(
        "Défis spéciaux",
        "Special challenges",
        "Desafíos especiales",
    ),
];

pub const LEADERBOARDS: [(&str, Tx); 7] = [
    ("🌍", Tx("Mondial", "Worldwide", "Mundial")),
    ("👯", Tx("Entre amis", "Friends", "Entre amigos")),
    ("📆", Tx("Hebdomadaire", "Weekly", "Semanal")),
    ("🗺️", Tx("Par monde", "Per world", "Por mundo")),
    ("🦊", Tx("Par personnage", "Per hero", "Por personaje")),
    ("🎯", Tx("Des missions", "Missions", "De misiones")),
    ("🎪", Tx("Événementiel", "Events", "De eventos")),
];

pub const LEADERBOARD_NOTE: Tx = Tx(
    "De la compétition sans multijoueur obligatoire en direct, avec des classements protégés contre la triche.",
    "Competition without mandatory live multiplayer, with leaderboards protected against cheating.",
    "Competición sin multijugador en directo obligatorio, con clasificaciones protegidas contra las trampas.",
);

pub const SCREENS: [(&str, Tx, [Tx; 6]); 3] = [
    (
        "🏠",
        Tx("Écran d’accueil", "Home screen", "Pantalla de inicio"),
        [
            Tx("Jouer", "Play", "Jugar"),
            Tx("Personnages", "Heroes", "Personajes"),
            Tx("Boutique", "Shop", "Tienda"),
            Tx("Mondes", "Worlds", "Mundos"),
            Tx("Missions", "Missions", "Misiones"),
            Tx("Classements", "Leaderboards", "Clasificaciones"),
        ],
    ),
    (
        "🏃",
        Tx("Pendant la course", "During the run", "Durante la carrera"),
        [
            Tx("Score", "Score", "Puntos"),
            Tx("Distance", "Distance", "Distancia"),
            Tx("Collectibles", "Collectibles", "Coleccionables"),
            Tx("Bonus actif", "Active power-up", "Potenciador activo"),
            Tx("Mission en cours", "Mission progress", "Misión en curso"),
            Tx("Pause", "Pause", "Pausa"),
        ],
    ),
    (
        "🏁",
        Tx("Fin de course", "End of run", "Fin de carrera"),
        [
            Tx("Score final", "Final score", "Puntuación final"),
            Tx("Pièces", "Coins", "Monedas"),
            Tx("Objets collectés", "Items collected", "Objetos recogidos"),
            Tx("Missions accomplies", "Missions done", "Misiones cumplidas"),
            Tx("Record personnel", "Personal best", "Récord personal"),
            Tx("Rejouer", "Play again", "Volver a jugar"),
        ],
    ),
];

// ----- Original features --------------------------------------------------------------

pub const FEATURES: [Card; 10] = [
    Card {
        emoji: "🌉",
        title: Tx("Les chemins vivants", "Living paths", "Caminos vivos"),
        text: Tx(
            "Le parcours se transforme pendant la course : des ponts se construisent, des tunnels apparaissent ou disparaissent.",
            "The track changes while you run: bridges build themselves, tunnels appear and vanish.",
            "El recorrido cambia mientras corres: se construyen puentes, aparecen y desaparecen túneles.",
        ),
    },
    Card {
        emoji: "🐝",
        title: Tx(
            "Le compagnon de course",
            "The running buddy",
            "El compañero de carrera",
        ),
        text: Tx(
            "Un petit compagnon réagit aux obstacles, aux bonus et aux décors. Il se collectionne et se personnalise.",
            "A little buddy reacts to obstacles, power-ups and scenery. Collect and customize them.",
            "Un pequeño compañero reacciona a obstáculos, potenciadores y decorados. Se colecciona y se personaliza.",
        ),
    },
    Card {
        emoji: "🗝️",
        title: Tx("Les routes secrètes", "Secret routes", "Rutas secretas"),
        text: Tx(
            "Certains éléments du décor ouvrent des passages cachés, des mini-parcours et des trésors rares.",
            "Some parts of the scenery open hidden passages, mini tracks and rare treasure.",
            "Algunos elementos del decorado abren pasajes ocultos, mini recorridos y tesoros raros.",
        ),
    },
    Card {
        emoji: "⛈️",
        title: Tx("Le monde météo", "Living weather", "El clima vivo"),
        text: Tx(
            "Pluie, neige, vent, orages et brouillard changent le parcours et ses effets visuels.",
            "Rain, snow, wind, storms and fog change the track and its visual effects.",
            "Lluvia, nieve, viento, tormentas y niebla cambian el recorrido y sus efectos.",
        ),
    },
    Card {
        emoji: "🦸",
        title: Tx("Les transformations", "Transformations", "Transformaciones"),
        text: Tx(
            "Certains collectibles transforment ton héros, avec de nouvelles animations et capacités.",
            "Some collectibles transform your hero, with new animations and abilities.",
            "Algunos coleccionables transforman a tu héroe, con nuevas animaciones y habilidades.",
        ),
    },
    Card {
        emoji: "🔱",
        title: Tx("Les embranchements", "Branching tracks", "Bifurcaciones"),
        text: Tx(
            "Choisis ton chemin : risques, récompenses et environnements différents.",
            "Pick your path: different risks, rewards and scenery.",
            "Elige tu camino: riesgos, recompensas y entornos diferentes.",
        ),
    },
    Card {
        emoji: "🏡",
        title: Tx(
            "Le quartier personnel",
            "Your own neighbourhood",
            "Tu propio barrio",
        ),
        text: Tx(
            "Tes courses rapportent de quoi construire bâtiments, décorations et maisons de héros.",
            "Your runs earn what you need to build buildings, decorations and hero houses.",
            "Tus carreras dan recursos para construir edificios, decoraciones y casas de héroes.",
        ),
    },
    Card {
        emoji: "🎵",
        title: Tx("Les courses musicales", "Music runs", "Carreras musicales"),
        text: Tx(
            "Des sections synchronisées avec la musique : saute et glisse en rythme.",
            "Sections synced to the music: jump and slide to the beat.",
            "Secciones sincronizadas con la música: salta y deslízate al ritmo.",
        ),
    },
    Card {
        emoji: "🌀",
        title: Tx(
            "Les portails de dimension",
            "Dimension portals",
            "Portales dimensionales",
        ),
        text: Tx(
            "Un portail te bascule dans un univers temporaire, avec d’autres ambiances et obstacles.",
            "A portal throws you into a temporary universe, with another mood and other obstacles.",
            "Un portal te lleva a un universo temporal, con otro ambiente y otros obstáculos.",
        ),
    },
    Card {
        emoji: "👻",
        title: Tx(
            "Le fantôme de ton record",
            "Your record’s ghost",
            "El fantasma de tu récord",
        ),
        text: Tx(
            "Ta meilleure course court à côté de toi : à toi de la battre.",
            "Your best run races next to you: now beat it.",
            "Tu mejor carrera corre a tu lado: te toca superarla.",
        ),
    },
];

// ----- Customization and shop ---------------------------------------------------------

pub const CUSTOM: [(&str, Tx); 12] = [
    ("🎩", Tx("Chapeaux", "Hats", "Sombreros")),
    ("🕶️", Tx("Lunettes", "Glasses", "Gafas")),
    ("👕", Tx("Tenues", "Outfits", "Trajes")),
    ("👟", Tx("Chaussures", "Shoes", "Zapatillas")),
    ("🎒", Tx("Sacs", "Bags", "Mochilas")),
    (
        "🌠",
        Tx("Traînées lumineuses", "Light trails", "Estelas de luz"),
    ),
    (
        "✨",
        Tx("Effets de saut", "Jump effects", "Efectos de salto"),
    ),
    (
        "💨",
        Tx("Effets de dash", "Dash effects", "Efectos de dash"),
    ),
    (
        "🏆",
        Tx(
            "Animations de victoire",
            "Victory animations",
            "Animaciones de victoria",
        ),
    ),
    ("😜", Tx("Emotes", "Emotes", "Emotes")),
    ("🐤", Tx("Compagnons", "Companions", "Compañeros")),
    (
        "🛹",
        Tx(
            "Skins de hoverboard",
            "Hoverboard skins",
            "Skins de hoverboard",
        ),
    ),
];

pub const CUSTOM_NOTE: Tx = Tx(
    "La personnalisation est purement visuelle : elle ne change jamais injustement les performances.",
    "Customization is purely visual: it never unfairly changes performance.",
    "La personalización es solo visual: nunca cambia injustamente el rendimiento.",
);

pub const SHOP: [(&str, Tx, Tx); 4] = [
    (
        "🦊",
        Tx("Personnages", "Heroes", "Personajes"),
        Tx(
            "Héros à débloquer",
            "Heroes to unlock",
            "Héroes para desbloquear",
        ),
    ),
    (
        "👗",
        Tx("Tenues", "Outfits", "Trajes"),
        Tx(
            "Costumes et accessoires",
            "Costumes and accessories",
            "Disfraces y accesorios",
        ),
    ),
    (
        "🐾",
        Tx("Compagnons", "Companions", "Compañeros"),
        Tx(
            "Petits animaux et créatures",
            "Little animals and creatures",
            "Animalitos y criaturas",
        ),
    ),
    (
        "🌈",
        Tx("Effets", "Effects", "Efectos"),
        Tx(
            "Traînées, animations et visuels",
            "Trails, animations and visuals",
            "Estelas, animaciones y visuales",
        ),
    ),
];

pub const FAIR_TITLE: Tx = Tx(
    "Une monétisation raisonnable",
    "Fair monetization",
    "Una monetización razonable",
);

pub const FAIR: [(&str, Tx); 6] = [
    ("🆓", Tx("Jeu gratuit", "Free to play", "Juego gratuito")),
    (
        "🎨",
        Tx(
            "Achats uniquement cosmétiques",
            "Cosmetic purchases only",
            "Compras solo cosméticas",
        ),
    ),
    (
        "🎫",
        Tx(
            "Pass saisonnier facultatif",
            "Optional season pass",
            "Pase de temporada opcional",
        ),
    ),
    (
        "👗",
        Tx("Packs de costumes", "Outfit packs", "Packs de trajes"),
    ),
    (
        "🦊",
        Tx("Packs de personnages", "Hero packs", "Packs de personajes"),
    ),
    (
        "🎁",
        Tx(
            "Offre de démarrage facultative",
            "Optional starter offer",
            "Oferta inicial opcional",
        ),
    ),
];

pub const NEVER: [Tx; 3] = [
    Tx(
        "Aucun mécanisme agressif",
        "No aggressive tricks",
        "Ningún mecanismo agresivo",
    ),
    Tx(
        "Aucun monde derrière un paywall",
        "No world behind a paywall",
        "Ningún mundo tras un muro de pago",
    ),
    Tx(
        "Aucun bonus payant qui fausse les classements",
        "No paid boost that skews leaderboards",
        "Ningún potenciador de pago que falsee las clasificaciones",
    ),
];

// ----- Seasons ------------------------------------------------------------------------

pub const SEASONS: [(&str, Tx); 8] = [
    ("🎄", Tx("Noël", "Christmas", "Navidad")),
    ("🎃", Tx("Halloween", "Halloween", "Halloween")),
    ("🌸", Tx("Printemps", "Spring", "Primavera")),
    ("☀️", Tx("Été", "Summer", "Verano")),
    (
        "🎂",
        Tx(
            "Anniversaire du jeu",
            "Game anniversary",
            "Aniversario del juego",
        ),
    ),
    (
        "🎨",
        Tx(
            "Festival des couleurs",
            "Colour festival",
            "Festival de colores",
        ),
    ),
    (
        "🌌",
        Tx("Événement Galaxy", "Galaxy event", "Evento Galaxy"),
    ),
    (
        "🐾",
        Tx(
            "Festival des animaux",
            "Animal festival",
            "Festival de animales",
        ),
    ),
];

pub const SEASON_BRINGS: [Tx; 7] = [
    Tx(
        "Un parcours temporaire",
        "A limited-time track",
        "Un recorrido temporal",
    ),
    Tx("Un personnage", "A hero", "Un personaje"),
    Tx("Des costumes", "Outfits", "Trajes"),
    Tx("Des missions", "Missions", "Misiones"),
    Tx("Des collectibles", "Collectibles", "Coleccionables"),
    Tx(
        "Une décoration spéciale",
        "Special decorations",
        "Una decoración especial",
    ),
    Tx("Une musique dédiée", "Its own music", "Una música propia"),
];

// ----- Art, sound, tech ---------------------------------------------------------------

pub const ART: [Tx; 11] = [
    Tx(
        "3D stylisée, sans réalisme excessif",
        "Stylized 3D, never over-realistic",
        "3D estilizado, sin realismo excesivo",
    ),
    Tx("Couleurs vibrantes", "Vibrant colours", "Colores vibrantes"),
    Tx(
        "Univers légèrement pastel",
        "A slightly pastel universe",
        "Universo ligeramente pastel",
    ),
    Tx(
        "Personnages aux formes rondes",
        "Round-shaped characters",
        "Personajes de formas redondas",
    ),
    Tx(
        "Animations fluides",
        "Smooth animations",
        "Animaciones fluidas",
    ),
    Tx(
        "Expressions faciales expressives",
        "Expressive faces",
        "Expresiones faciales expresivas",
    ),
    Tx(
        "Éclairage dynamique",
        "Dynamic lighting",
        "Iluminación dinámica",
    ),
    Tx(
        "Décors très détaillés",
        "Richly detailed scenery",
        "Decorados muy detallados",
    ),
    Tx(
        "Effets de particules",
        "Particle effects",
        "Efectos de partículas",
    ),
    Tx(
        "Environnements vivants",
        "Living environments",
        "Entornos vivos",
    ),
    Tx(
        "Interface moderne et minimaliste",
        "A modern, minimal interface",
        "Interfaz moderna y minimalista",
    ),
];

pub const SOUND: [(&str, Tx); 12] = [
    (
        "🎼",
        Tx(
            "Une musique par monde",
            "Music for every world",
            "Música por mundo",
        ),
    ),
    (
        "📈",
        Tx(
            "Musique qui suit la vitesse",
            "Music that follows your speed",
            "Música que sigue la velocidad",
        ),
    ),
    (
        "🪙",
        Tx("Sons de collecte", "Pickup sounds", "Sonidos de recogida"),
    ),
    ("⤴️", Tx("Sons de saut", "Jump sounds", "Sonidos de salto")),
    (
        "🛷",
        Tx(
            "Sons de glissade",
            "Slide sounds",
            "Sonidos de deslizamiento",
        ),
    ),
    ("💨", Tx("Sons de dash", "Dash sounds", "Sonidos de dash")),
    (
        "💥",
        Tx("Sons de collision", "Crash sounds", "Sonidos de choque"),
    ),
    (
        "🔘",
        Tx("Sons des menus", "Menu sounds", "Sonidos de menús"),
    ),
    (
        "🦊",
        Tx(
            "Voix des personnages",
            "Character voices",
            "Voces de personajes",
        ),
    ),
    (
        "🎪",
        Tx("Sons des événements", "Event sounds", "Sonidos de eventos"),
    ),
    ("👹", Tx("Sons des boss", "Boss sounds", "Sonidos de jefes")),
    ("🌿", Tx("Ambiances", "Ambience", "Ambientes")),
];

pub const PLATFORMS: [(&str, &str, Tx); 2] = [
    (
        "🍎",
        "iOS",
        Tx(
            "Développé nativement en Swift pour iPhone et iPad, avec le rendu Metal, le 120 Hz ProMotion et les retours haptiques.",
            "Built natively in Swift for iPhone and iPad, with Metal rendering, 120 Hz ProMotion and haptics.",
            "Desarrollado de forma nativa en Swift para iPhone y iPad, con renderizado Metal, 120 Hz ProMotion y háptica.",
        ),
    ),
    (
        "🤖",
        "Android",
        Tx(
            "Conçu dès le départ pour Android, avec les mêmes mondes, la même progression et des sauvegardes compatibles.",
            "Designed for Android from day one, with the same worlds, the same progression and compatible saves.",
            "Pensado para Android desde el primer día, con los mismos mundos, la misma progresión y partidas compatibles.",
        ),
    ),
];

pub const TECH: [(&str, Tx); 14] = [
    (
        "👆",
        Tx("Contrôles tactiles", "Touch controls", "Controles táctiles"),
    ),
    (
        "📱",
        Tx(
            "Toutes les tailles d’écran",
            "Every screen size",
            "Todos los tamaños de pantalla",
        ),
    ),
    (
        "🎯",
        Tx("60 FPS visés", "60 FPS target", "60 FPS de objetivo"),
    ),
    (
        "⚡",
        Tx(
            "120 Hz sur appareils compatibles",
            "120 Hz on supported devices",
            "120 Hz en dispositivos compatibles",
        ),
    ),
    (
        "🎮",
        Tx("Optimisation GPU", "GPU optimization", "Optimización GPU"),
    ),
    (
        "🌡️",
        Tx("Gestion thermique", "Thermal management", "Gestión térmica"),
    ),
    (
        "🔋",
        Tx(
            "Économie de batterie",
            "Battery friendly",
            "Ahorro de batería",
        ),
    ),
    (
        "💾",
        Tx("Sauvegarde locale", "Local saves", "Guardado local"),
    ),
    (
        "☁️",
        Tx(
            "Sauvegarde cloud optionnelle",
            "Optional cloud saves",
            "Guardado en la nube opcional",
        ),
    ),
    (
        "✈️",
        Tx(
            "Courses hors ligne",
            "Offline runs",
            "Carreras sin conexión",
        ),
    ),
    (
        "📳",
        Tx(
            "Audio et vibrations réglables",
            "Adjustable audio and haptics",
            "Audio y vibración ajustables",
        ),
    ),
    ("♿", Tx("Accessibilité", "Accessibility", "Accesibilidad")),
    (
        "📞",
        Tx(
            "Gestion des interruptions",
            "Handles interruptions",
            "Gestión de interrupciones",
        ),
    ),
    (
        "🧪",
        Tx(
            "Testé sur anciens et récents appareils",
            "Tested on old and new devices",
            "Probado en dispositivos antiguos y nuevos",
        ),
    ),
];

// ----- Version 1 ----------------------------------------------------------------------

pub const V1: [(&str, Tx, &str); 17] = [
    ("🌍", Tx("Mondes", "Worlds", "Mundos"), "3"),
    ("🦊", Tx("Personnages", "Heroes", "Personajes"), "10"),
    ("👗", Tx("Costumes", "Outfits", "Trajes"), "30"),
    ("🐾", Tx("Compagnons", "Companions", "Compañeros"), "5"),
    ("🧲", Tx("Bonus", "Power-ups", "Potenciadores"), "10"),
    (
        "🎮",
        Tx("Modes de jeu", "Game modes", "Modos de juego"),
        "4",
    ),
    (
        "📅",
        Tx(
            "Missions quotidiennes",
            "Daily missions",
            "Misiones diarias",
        ),
        "✓",
    ),
    (
        "🗓️",
        Tx(
            "Missions hebdomadaires",
            "Weekly missions",
            "Misiones semanales",
        ),
        "✓",
    ),
    ("👹", Tx("Boss", "Bosses", "Jefes"), "3"),
    (
        "🗝️",
        Tx("Parcours secrets", "Secret tracks", "Recorridos secretos"),
        "✓",
    ),
    (
        "🏆",
        Tx("Classements", "Leaderboards", "Clasificaciones"),
        "✓",
    ),
    ("🛍️", Tx("Boutique", "Shop", "Tienda"), "✓"),
    ("🎪", Tx("Événements", "Events", "Eventos"), "✓"),
    ("💾", Tx("Sauvegarde", "Saves", "Guardado"), "✓"),
    ("🍎", Tx("iOS (Swift)", "iOS (Swift)", "iOS (Swift)"), "✓"),
    ("🤖", Tx("Android", "Android", "Android"), "✓"),
    ("✈️", Tx("Hors ligne", "Offline", "Sin conexión"), "✓"),
];

pub const V1_LEAD: Tx = Tx(
    "ZOOMORA V1 : un véritable jeu, pas une simple démonstration. Un objectif de contenu ambitieux, réparti par étapes de développement et de tests.",
    "ZOOMORA V1: a real game, not just a demo. An ambitious content goal, delivered in development and testing stages.",
    "ZOOMORA V1: un juego de verdad, no una simple demo. Un objetivo de contenido ambicioso, repartido en etapas de desarrollo y pruebas.",
);

pub const STEPS: [(&str, Tx, Tx); 5] = [
    (
        "✏️",
        Tx("Concept", "Concept", "Concepto"),
        Tx(
            "Univers, héros, mondes et mécaniques.",
            "Universe, heroes, worlds and mechanics.",
            "Universo, héroes, mundos y mecánicas.",
        ),
    ),
    (
        "🧪",
        Tx("Prototype", "Prototype", "Prototipo"),
        Tx(
            "La course, les gestes et les premiers obstacles.",
            "The run, the gestures and the first obstacles.",
            "La carrera, los gestos y los primeros obstáculos.",
        ),
    ),
    (
        "🛠️",
        Tx("Production", "Production", "Producción"),
        Tx(
            "Trois mondes, dix héros, boss et missions.",
            "Three worlds, ten heroes, bosses and missions.",
            "Tres mundos, diez héroes, jefes y misiones.",
        ),
    ),
    (
        "🧑‍🤝‍🧑",
        Tx("Bêta", "Beta", "Beta"),
        Tx(
            "Tests sur de vrais appareils, anciens et récents.",
            "Tests on real devices, old and new.",
            "Pruebas en dispositivos reales, antiguos y nuevos.",
        ),
    ),
    (
        "🚀",
        Tx("Lancement", "Launch", "Lanzamiento"),
        Tx(
            "App Store, Google Play, puis les saisons.",
            "App Store, Google Play, then the seasons.",
            "App Store, Google Play y luego las temporadas.",
        ),
    ),
];

// ----- FAQ ----------------------------------------------------------------------------

pub const FAQ: [(Tx, Tx); 10] = [
    (
        Tx(
            "Qu’est-ce que ZOOMORA ?",
            "What is ZOOMORA?",
            "¿Qué es ZOOMORA?",
        ),
        Tx(
            "Un jeu mobile arcade de course infinie en 3D : ton petit héros court sans arrêt dans des mondes colorés, et tu le diriges avec des gestes simples.",
            "A 3D arcade endless runner for mobile: your little hero runs non-stop through colourful worlds, and you steer with simple gestures.",
            "Un juego arcade móvil de carreras infinitas en 3D: tu pequeño héroe corre sin parar por mundos de colores y lo diriges con gestos sencillos.",
        ),
    ),
    (
        Tx(
            "Sur quels appareils ?",
            "On which devices?",
            "¿En qué dispositivos?",
        ),
        Tx(
            "iPhone et iPad (application native en Swift) et Android.",
            "iPhone and iPad (a native Swift app) and Android.",
            "iPhone y iPad (aplicación nativa en Swift) y Android.",
        ),
    ),
    (
        Tx("Le jeu est-il gratuit ?", "Is it free?", "¿Es gratis?"),
        Tx(
            "Oui. Les achats sont uniquement cosmétiques et facultatifs : aucun monde n’est bloqué derrière un paiement.",
            "Yes. Purchases are cosmetic and optional only: no world is locked behind a payment.",
            "Sí. Las compras son solo cosméticas y opcionales: ningún mundo está bloqueado tras un pago.",
        ),
    ),
    (
        Tx(
            "Peut-on jouer hors ligne ?",
            "Can I play offline?",
            "¿Se puede jugar sin conexión?",
        ),
        Tx(
            "Oui, les courses principales fonctionnent sans connexion. Les classements et événements se synchronisent quand tu reviens en ligne.",
            "Yes, the main runs work without a connection. Leaderboards and events sync when you are back online.",
            "Sí, las carreras principales funcionan sin conexión. Las clasificaciones y eventos se sincronizan al volver a estar en línea.",
        ),
    ),
    (
        Tx(
            "Combien de héros et de mondes ?",
            "How many heroes and worlds?",
            "¿Cuántos héroes y mundos?",
        ),
        Tx(
            "La version 1 vise 10 héros et 3 mondes, puis la collection grandit à chaque saison jusqu’aux 8 mondes de ZOOMORA.",
            "Version 1 aims for 10 heroes and 3 worlds, then the collection grows every season up to ZOOMORA’s 8 worlds.",
            "La versión 1 apunta a 10 héroes y 3 mundos, y la colección crece cada temporada hasta los 8 mundos de ZOOMORA.",
        ),
    ),
    (
        Tx(
            "Les héros payants sont-ils plus forts ?",
            "Are paid heroes stronger?",
            "¿Los héroes de pago son más fuertes?",
        ),
        Tx(
            "Non. Tous les héros se débloquent en jouant, et l’apparence ne change jamais injustement les performances.",
            "No. Every hero can be unlocked by playing, and looks never unfairly change performance.",
            "No. Todos los héroes se desbloquean jugando, y la apariencia nunca cambia injustamente el rendimiento.",
        ),
    ),
    (
        Tx(
            "Qu’est-ce qu’une poursuite de boss ?",
            "What is a boss chase?",
            "¿Qué es una persecución de jefe?",
        ),
        Tx(
            "Un robot, un dragon, un requin… te poursuit et modifie le parcours : il détruit des obstacles, envoie des projectiles et ouvre des passages.",
            "A robot, a dragon, a shark… chases you and changes the track: it smashes obstacles, throws projectiles and opens paths.",
            "Un robot, un dragón, un tiburón… te persigue y cambia el recorrido: destruye obstáculos, lanza proyectiles y abre pasos.",
        ),
    ),
    (
        Tx(
            "Le jeu est-il adapté aux enfants ?",
            "Is it suitable for kids?",
            "¿Es apto para niños?",
        ),
        Tx(
            "ZOOMORA est pensé pour tous : pas de violence, des personnages tout ronds et des réglages d’accessibilité.",
            "ZOOMORA is made for everyone: no violence, round friendly characters and accessibility settings.",
            "ZOOMORA está pensado para todos: sin violencia, personajes redondos y ajustes de accesibilidad.",
        ),
    ),
    (
        Tx("Quand sort-il ?", "When does it come out?", "¿Cuándo sale?"),
        Tx(
            "ZOOMORA est en développement. Installe ce site sur ton écran d’accueil pour suivre les nouvelles.",
            "ZOOMORA is in development. Install this site on your home screen to follow the news.",
            "ZOOMORA está en desarrollo. Instala este sitio en tu pantalla de inicio para seguir las novedades.",
        ),
    ),
    (
        Tx(
            "Avec quoi est fait ce site ?",
            "What is this site built with?",
            "¿Con qué está hecho este sitio?",
        ),
        Tx(
            "Entièrement en Rust, avec le framework Paquets : pages rendues par le serveur et îlots WebAssembly, dont la démo jouable.",
            "Entirely in Rust, with the Paquets framework: server-rendered pages and WebAssembly islands, including the playable demo.",
            "Totalmente en Rust, con el framework Paquets: páginas renderizadas en el servidor e islas WebAssembly, incluida la demo jugable.",
        ),
    ),
];

// ----- Press --------------------------------------------------------------------------

pub const PRESS_TEXT: [Tx; 4] = [
    Tx(
        "ZOOMORA est un jeu de course infinie en 3D dans lequel de petits héros adorables parcourent des mondes extraordinaires remplis d’obstacles, de trésors, de surprises et de secrets.",
        "ZOOMORA is a 3D endless runner in which adorable little heroes race through extraordinary worlds full of obstacles, treasures, surprises and secrets.",
        "ZOOMORA es un juego de carreras infinitas en 3D en el que pequeños héroes adorables recorren mundos extraordinarios llenos de obstáculos, tesoros, sorpresas y secretos.",
    ),
    Tx(
        "Saute, glisse, esquive, accélère et découvre des parcours toujours plus surprenants. Explore des villes futuristes, des forêts enchantées, des îles tropicales, des mondes sucrés et des galaxies mystérieuses.",
        "Jump, slide, dodge, boost and discover ever more surprising tracks. Explore futuristic cities, enchanted forests, tropical islands, sugary worlds and mysterious galaxies.",
        "Salta, deslízate, esquiva, acelera y descubre recorridos cada vez más sorprendentes. Explora ciudades futuristas, bosques encantados, islas tropicales, mundos dulces y galaxias misteriosas.",
    ),
    Tx(
        "Collectionne des personnages, débloque des costumes, améliore tes bonus, découvre des passages secrets, affronte des créatures gigantesques et construis ta propre aventure.",
        "Collect heroes, unlock outfits, upgrade your power-ups, find secret passages, face gigantic creatures and build your own adventure.",
        "Colecciona personajes, desbloquea trajes, mejora tus potenciadores, descubre pasajes secretos, enfréntate a criaturas gigantes y construye tu propia aventura.",
    ),
    Tx(
        "Chaque course est une nouvelle occasion de battre ton record, de découvrir un secret ou de débloquer une récompense. Le monde de ZOOMORA n’attend que toi. 🐾",
        "Every run is a new chance to beat your record, find a secret or unlock a reward. The world of ZOOMORA is waiting for you. 🐾",
        "Cada carrera es una nueva ocasión de batir tu récord, descubrir un secreto o desbloquear una recompensa. El mundo de ZOOMORA te está esperando. 🐾",
    ),
];

pub const FACTS: [(Tx, Tx); 6] = [
    (
        Tx("Genre", "Genre", "Género"),
        Tx(
            "Course infinie, arcade",
            "Endless runner, arcade",
            "Carreras infinitas, arcade",
        ),
    ),
    (
        Tx("Plateformes", "Platforms", "Plataformas"),
        Tx(
            "iOS (Swift), Android",
            "iOS (Swift), Android",
            "iOS (Swift), Android",
        ),
    ),
    (
        Tx("Modèle", "Model", "Modelo"),
        Tx(
            "Gratuit, cosmétiques facultatifs",
            "Free, optional cosmetics",
            "Gratis, cosméticos opcionales",
        ),
    ),
    (
        Tx("Public", "Audience", "Público"),
        Tx("Tout public", "Everyone", "Todos los públicos"),
    ),
    (
        Tx("Langues", "Languages", "Idiomas"),
        Tx(
            "Français, anglais, espagnol",
            "French, English, Spanish",
            "Francés, inglés, español",
        ),
    ),
    (
        Tx("Statut", "Status", "Estado"),
        Tx("En développement", "In development", "En desarrollo"),
    ),
];

pub const PALETTE: [(&str, &str); 6] = [
    ("Zoomora Pink", "#ff5fa2"),
    ("Sunny", "#ffd23f"),
    ("Fox", "#ff8a3d"),
    ("Mint", "#4fd8b0"),
    ("Sky", "#6ec3ff"),
    ("Night", "#1b1036"),
];

// ----- Footer -------------------------------------------------------------------------

pub mod footer {
    use crate::i18n::Tx;

    pub const ABOUT: Tx = Tx(
        "Le jeu de course infini aux héros adorables. Saute, glisse, esquive et explore huit mondes vivants.",
        "The endless runner with adorable heroes. Jump, slide, dodge and explore eight living worlds.",
        "El juego de carreras infinitas con héroes adorables. Salta, deslízate, esquiva y explora ocho mundos vivos.",
    );
    pub const GAME: Tx = Tx("Le jeu", "The game", "El juego");
    pub const UNIVERSE: Tx = Tx("L’univers", "The universe", "El universo");
    pub const RESOURCES: Tx = Tx("Ressources", "Resources", "Recursos");
    pub const LEGAL: Tx = Tx("Légal", "Legal", "Legal");
    pub const DOWNLOAD: Tx = Tx("Télécharger", "Download", "Descargar");
    pub const SOURCE: Tx = Tx("Code source", "Source code", "Código fuente");
    pub const SITEMAP: Tx = Tx("Plan du site", "Sitemap", "Mapa del sitio");
    pub const NEWS_TITLE: Tx = Tx(
        "Ne rate aucune course",
        "Never miss a run",
        "No te pierdas ninguna carrera",
    );
    pub const NEWS_TEXT: Tx = Tx(
        "Installe le site sur ton écran d’accueil : il fonctionne même hors ligne.",
        "Install the site on your home screen: it even works offline.",
        "Instala el sitio en tu pantalla de inicio: funciona incluso sin conexión.",
    );
    pub const BUILT: Tx = Tx(
        "Site écrit en Rust avec Paquets · Jeu iOS en Swift",
        "Website written in Rust with Paquets · iOS game in Swift",
        "Sitio escrito en Rust con Paquets · Juego iOS en Swift",
    );
    pub const RIGHTS: Tx = Tx(
        "Tous droits réservés.",
        "All rights reserved.",
        "Todos los derechos reservados.",
    );
    pub const NO_COOKIES: Tx = Tx(
        "Aucun cookie publicitaire",
        "No advertising cookies",
        "Sin cookies publicitarias",
    );
    pub const OFFLINE: Tx = Tx(
        "Disponible hors ligne",
        "Works offline",
        "Disponible sin conexión",
    );
    pub const ACCESSIBLE: Tx = Tx("Pensé mobile d’abord", "Mobile first", "Pensado para móvil");
    pub const STATUS: Tx = Tx("En développement", "In development", "En desarrollo");
    pub const PLAY_DEMO: Tx = Tx("Démo jouable", "Playable demo", "Demo jugable");
    pub const MODES: Tx = Tx("Modes de jeu", "Game modes", "Modos de juego");
    pub const BOSSES: Tx = Tx(
        "Poursuites de boss",
        "Boss chases",
        "Persecuciones de jefes",
    );
    pub const SHOP: Tx = Tx("Boutique", "Shop", "Tienda");
    pub const SEASONS: Tx = Tx("Saisons", "Seasons", "Temporadas");
    pub const PRESS_KIT: Tx = Tx("Kit presse", "Press kit", "Kit de prensa");
    pub const LOGO: Tx = Tx("Logo (SVG)", "Logo (SVG)", "Logo (SVG)");
}

// ----- Legal pages --------------------------------------------------------------------

pub const PRIVACY: [(Tx, Tx); 5] = [
    (
        Tx("En bref", "In short", "En resumen"),
        Tx(
            "Ce site de présentation ne demande aucun compte, n’affiche aucune publicité et ne dépose aucun cookie de suivi.",
            "This presentation site asks for no account, shows no ads and sets no tracking cookies.",
            "Este sitio de presentación no pide cuenta, no muestra publicidad y no instala cookies de seguimiento.",
        ),
    ),
    (
        Tx("Stockage local", "Local storage", "Almacenamiento local"),
        Tx(
            "Ton meilleur score de la démo et ton héros préféré sont gardés uniquement dans ton navigateur (localStorage). Ils ne quittent jamais ton appareil.",
            "Your best demo score and favourite hero are kept only in your browser (localStorage). They never leave your device.",
            "Tu mejor puntuación de la demo y tu héroe favorito se guardan solo en tu navegador (localStorage). Nunca salen de tu dispositivo.",
        ),
    ),
    (
        Tx("Hors ligne", "Offline", "Sin conexión"),
        Tx(
            "Un service worker garde une copie des pages pour qu’elles s’ouvrent sans réseau. Tu peux l’effacer depuis les réglages de ton navigateur.",
            "A service worker keeps a copy of the pages so they open without a network. You can clear it from your browser settings.",
            "Un service worker guarda una copia de las páginas para abrirlas sin red. Puedes borrarla desde los ajustes del navegador.",
        ),
    ),
    (
        Tx("Polices", "Fonts", "Fuentes"),
        Tx(
            "Les polices sont chargées depuis Google Fonts, qui reçoit ton adresse IP lors du téléchargement.",
            "Fonts are loaded from Google Fonts, which receives your IP address when downloading them.",
            "Las fuentes se cargan desde Google Fonts, que recibe tu dirección IP al descargarlas.",
        ),
    ),
    (
        Tx("Hébergement", "Hosting", "Alojamiento"),
        Tx(
            "Le site est hébergé par Heroku (Salesforce) et GitHub Pages (GitHub), qui peuvent conserver des journaux techniques.",
            "The site is hosted by Heroku (Salesforce) and GitHub Pages (GitHub), which may keep technical logs.",
            "El sitio está alojado en Heroku (Salesforce) y GitHub Pages (GitHub), que pueden conservar registros técnicos.",
        ),
    ),
];

pub const LEGAL: [(Tx, Tx); 4] = [
    (
        Tx("Éditeur", "Publisher", "Editor"),
        Tx(
            "ZOOMORA, projet de jeu indépendant. Contact : via le dépôt GitHub du projet.",
            "ZOOMORA, an independent game project. Contact: through the project’s GitHub repository.",
            "ZOOMORA, proyecto de juego independiente. Contacto: a través del repositorio GitHub del proyecto.",
        ),
    ),
    (
        Tx("Hébergeurs", "Hosts", "Alojamiento"),
        Tx(
            "Heroku, Salesforce Inc., 415 Mission Street, San Francisco, CA 94105, États-Unis. GitHub Pages, GitHub Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, États-Unis.",
            "Heroku, Salesforce Inc., 415 Mission Street, San Francisco, CA 94105, USA. GitHub Pages, GitHub Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, USA.",
            "Heroku, Salesforce Inc., 415 Mission Street, San Francisco, CA 94105, EE. UU. GitHub Pages, GitHub Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, EE. UU.",
        ),
    ),
    (
        Tx("Nom du jeu", "Game name", "Nombre del juego"),
        Tx(
            "Le nom ZOOMORA remplace le nom de travail ZOOMI ; il fera l’objet de vérifications de marques avant la sortie du jeu.",
            "The name ZOOMORA replaces the working title ZOOMI; trademark checks will be made before the game is released.",
            "El nombre ZOOMORA sustituye al nombre provisional ZOOMI; se verificarán las marcas antes del lanzamiento del juego.",
        ),
    ),
    (
        Tx("Propriété", "Ownership", "Propiedad"),
        Tx(
            "Les personnages, mondes, textes et illustrations de ZOOMORA sont protégés. Toute reproduction sans autorisation est interdite.",
            "ZOOMORA’s characters, worlds, texts and artwork are protected. Any reproduction without permission is forbidden.",
            "Los personajes, mundos, textos e ilustraciones de ZOOMORA están protegidos. Se prohíbe toda reproducción sin autorización.",
        ),
    ),
];

/// Every French, English and Spanish text of a list, for the tests.
pub fn all_texts() -> Vec<Tx> {
    let mut all = Vec::new();
    all.extend(PILLARS.iter().flat_map(|c| [c.title, c.text]));
    all.extend(FEATURES.iter().flat_map(|c| [c.title, c.text]));
    all.extend(HEROES.iter().flat_map(|h| [h.kind, h.bio, h.rarity]));
    all.extend(WORLDS.iter().flat_map(|w| [w.text]));
    all.extend(FAQ.iter().flat_map(|(q, a)| [*q, *a]));
    all
}
