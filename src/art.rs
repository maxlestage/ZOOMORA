//! The 2D art of the site, drawn in Rust: the heroes (SVG, animated by CSS through
//! their `h-*` classes), the logo and the little icons.

use crate::content::{HEROES, Hero, Species};

const INK: &str = "#2b2440";

/// The SVG of a hero. Every moving part has a class (`h-rig`, `h-ear`, `h-eye`,
/// `h-tail`, `h-arm`, `h-foot`, `h-wing`…) that the stylesheet animates according to
/// the `data-anim` of an ancestor.
pub fn hero_svg(hero: &Hero) -> String {
    let (body, belly, accent) = hero.colors;
    let mut back = String::new(); // behind the body: tail, ears, wings
    let mut front = String::new(); // over the face: muzzle, accessories
    let mut eyes = default_eyes();
    let mut limbs = body.to_owned();
    let mut feet = darker(body);
    let id = hero.id;
    let outline = darker(&darker(body));
    let mut body_shape = format!(
        r##"<ellipse class="h-body" cx="100" cy="128" rx="66" ry="62" fill="url(#zm-b-{id})" stroke="{outline}" stroke-width="3"/><ellipse cx="100" cy="152" rx="40" ry="31" fill="{belly}"/><ellipse cx="94" cy="142" rx="22" ry="10" fill="#fff" opacity=".35"/>"##
    );
    match hero.species {
        Species::Fox => {
            back.push_str(&format!(
                r##"<g class="h-tail"><path d="M150 160 C196 150 204 96 176 78 C170 108 158 126 138 140 Z" fill="{body}"/><path d="M176 78 C186 92 188 106 184 116 C176 108 172 96 176 78 Z" fill="#fff"/></g><g class="h-ear h-ear--l"><path d="M50 92 L56 30 L98 72 Z" fill="{body}"/><path d="M60 80 L62 46 L86 70 Z" fill="{INK}" opacity=".85"/></g><g class="h-ear h-ear--r"><path d="M150 92 L144 30 L102 72 Z" fill="{body}"/><path d="M140 80 L138 46 L114 70 Z" fill="{INK}" opacity=".85"/></g>"##
            ));
            front.push_str(&format!(
                r##"<path d="M70 128 Q100 168 130 128 Q100 140 70 128 Z" fill="{belly}"/><ellipse cx="100" cy="131" rx="7" ry="5" fill="{INK}"/>"##
            ));
        }
        Species::Rabbit => {
            back.push_str(&format!(
                r##"<g class="h-tail"><circle cx="160" cy="166" r="16" fill="#fff"/></g><g class="h-ear h-ear--l"><ellipse cx="74" cy="44" rx="15" ry="46" fill="{body}" transform="rotate(-12 74 44)"/><ellipse cx="74" cy="48" rx="7" ry="34" fill="{accent}" opacity=".7" transform="rotate(-12 74 48)"/></g><g class="h-ear h-ear--r"><ellipse cx="126" cy="44" rx="15" ry="46" fill="{body}" transform="rotate(12 126 44)"/><ellipse cx="126" cy="48" rx="7" ry="34" fill="{accent}" opacity=".7" transform="rotate(12 126 48)"/></g>"##
            ));
            front.push_str(&format!(
                r##"<ellipse cx="100" cy="130" rx="6" ry="4.5" fill="{accent}"/><rect x="94" y="140" width="12" height="9" rx="2" fill="#fff" stroke="{INK}" stroke-width="1.5"/>"##
            ));
        }
        Species::Panda => {
            back.push_str(&format!(
                r##"<g class="h-ear h-ear--l"><circle cx="52" cy="76" r="22" fill="{INK}"/></g><g class="h-ear h-ear--r"><circle cx="148" cy="76" r="22" fill="{INK}"/></g><g class="h-tail"><circle cx="164" cy="168" r="12" fill="{INK}"/></g>"##
            ));
            eyes = format!(
                r##"<ellipse cx="76" cy="116" rx="18" ry="22" fill="{INK}" transform="rotate(-20 76 116)"/><ellipse cx="124" cy="116" rx="18" ry="22" fill="{INK}" transform="rotate(20 124 116)"/><g class="h-eye"><circle cx="78" cy="114" r="8" fill="#fff"/><circle cx="80" cy="115" r="5" fill="{INK}"/><circle cx="122" cy="114" r="8" fill="#fff"/><circle cx="120" cy="115" r="5" fill="{INK}"/></g>"##
            );
            limbs = INK.to_owned();
            feet = INK.to_owned();
            front.push_str(&format!(
                r##"<ellipse cx="100" cy="134" rx="8" ry="5.5" fill="{INK}"/><g class="h-prop"><rect x="150" y="96" width="9" height="70" rx="4" fill="#7ac74f" transform="rotate(18 154 130)"/><path d="M162 104 q14 -8 20 2 q-12 4 -20 -2Z" fill="#9be15d"/></g>"##
            ));
        }
        Species::Monster => {
            back.push_str(&format!(
                r##"<g class="h-ear h-ear--l"><path d="M62 78 L70 40 L88 72 Z" fill="{accent}"/></g><g class="h-ear h-ear--r"><path d="M138 78 L130 40 L112 72 Z" fill="{accent}"/></g>"##
            ));
            body_shape = format!(
                r##"<circle class="h-body" cx="100" cy="126" r="68" fill="{body}"/><circle cx="62" cy="150" r="7" fill="{accent}" opacity=".5"/><circle cx="142" cy="102" r="9" fill="{accent}" opacity=".5"/><circle cx="134" cy="164" r="5" fill="{accent}" opacity=".5"/><ellipse cx="100" cy="156" rx="36" ry="26" fill="{belly}"/>"##
            );
            eyes = format!(
                r##"<g class="h-eye"><ellipse cx="100" cy="110" rx="24" ry="26" fill="#fff"/><circle cx="104" cy="112" r="13" fill="{INK}"/><circle cx="109" cy="106" r="5" fill="#fff"/></g>"##
            );
            front.push_str(&format!(
                r##"<path d="M84 146 Q100 160 116 146" fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round"/><path d="M94 149 L98 157 L102 149 Z" fill="#fff"/>"##
            ));
        }
        Species::Cat => {
            back.push_str(&format!(
                r##"<g class="h-tail"><path d="M152 168 C186 168 190 130 172 112 C168 106 176 100 180 106 C200 132 192 178 156 178 Z" fill="{body}"/></g><g class="h-ear h-ear--l"><path d="M52 96 L58 48 L94 78 Z" fill="{body}"/><path d="M62 86 L64 60 L84 78 Z" fill="#ffb4c6"/></g><g class="h-ear h-ear--r"><path d="M148 96 L142 48 L106 78 Z" fill="{body}"/><path d="M138 86 L136 60 L116 78 Z" fill="#ffb4c6"/></g>"##
            ));
            front.push_str(&format!(
                r##"<path d="M95 128 L105 128 L100 134 Z" fill="#ff7aa2"/><g stroke="{INK}" stroke-width="2" stroke-linecap="round" opacity=".7"><path d="M60 128 L82 132"/><path d="M60 140 L82 138"/><path d="M140 128 L118 132"/><path d="M140 140 L118 138"/></g><g class="h-scarf"><path d="M58 160 Q100 182 142 160 L142 172 Q100 194 58 172 Z" fill="{accent}"/><path d="M128 168 L150 200 L136 202 L122 172 Z" fill="{accent}"/></g>"##
            ));
        }
        Species::Night => {
            back.push_str(&format!(
                r##"<g class="h-wing h-wing--l"><path d="M44 120 C10 96 4 140 14 150 C22 140 30 150 34 160 C38 150 48 152 52 158 Z" fill="{belly}"/></g><g class="h-wing h-wing--r"><path d="M156 120 C190 96 196 140 186 150 C178 140 170 150 166 160 C162 150 152 152 148 158 Z" fill="{belly}"/></g><g class="h-ear h-ear--l"><path d="M58 88 L54 26 L92 74 Z" fill="{body}"/></g><g class="h-ear h-ear--r"><path d="M142 88 L146 26 L108 74 Z" fill="{body}"/></g>"##
            ));
            eyes = format!(
                r##"<g class="h-eye h-glow"><ellipse cx="78" cy="114" rx="14" ry="16" fill="{accent}"/><ellipse cx="80" cy="116" rx="5" ry="9" fill="{INK}"/><ellipse cx="122" cy="114" rx="14" ry="16" fill="{accent}"/><ellipse cx="120" cy="116" rx="5" ry="9" fill="{INK}"/></g>"##
            );
            front.push_str(
                r##"<path d="M90 140 Q100 148 110 140" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round"/><path d="M92 141 L95 147 L98 142 Z" fill="#fff"/><path d="M102 142 L105 147 L108 141 Z" fill="#fff"/>"##,
            );
        }
        Species::Robot => {
            back.push_str(&format!(
                r##"<g class="h-ear h-ear--l"><line x1="100" y1="64" x2="100" y2="36" stroke="{INK}" stroke-width="4"/><circle class="h-led" cx="100" cy="30" r="9" fill="{accent}"/></g><g class="h-ear h-ear--r"><rect x="26" y="112" width="12" height="28" rx="5" fill="{INK}"/><rect x="162" y="112" width="12" height="28" rx="5" fill="{INK}"/></g>"##
            ));
            body_shape = format!(
                r##"<rect class="h-body" x="36" y="64" width="128" height="128" rx="40" fill="{body}"/><rect x="66" y="150" width="68" height="30" rx="12" fill="{belly}"/><circle cx="80" cy="165" r="5" fill="{accent}"/><circle cx="100" cy="165" r="5" fill="#ff5fa2"/><circle cx="120" cy="165" r="5" fill="#ffd23f"/>"##
            );
            eyes = format!(
                r##"<rect x="52" y="86" width="96" height="56" rx="20" fill="{INK}"/><g class="h-eye"><rect x="70" y="102" width="16" height="20" rx="6" fill="{accent}"/><rect x="114" y="102" width="16" height="20" rx="6" fill="{accent}"/></g><path d="M88 128 Q100 136 112 128" fill="none" stroke="{accent}" stroke-width="3" stroke-linecap="round"/>"##
            );
            limbs = darker(body);
        }
        Species::Magic => {
            back.push_str(
                r##"<g class="h-wing h-wing--l"><ellipse cx="40" cy="104" rx="30" ry="18" fill="#fff" opacity=".7" transform="rotate(-30 40 104)"/></g><g class="h-wing h-wing--r"><ellipse cx="160" cy="104" rx="30" ry="18" fill="#fff" opacity=".7" transform="rotate(30 160 104)"/></g><g class="h-aura"><circle cx="100" cy="126" r="86" fill="#fff" opacity=".18"/></g>"##,
            );
            front.push_str(&format!(
                r##"<g class="h-ear h-ear--l"><path d="M100 46 L108 66 L130 66 L112 78 L119 99 L100 86 L81 99 L88 78 L70 66 L92 66 Z" fill="#ffd23f" transform="translate(50 33) scale(.5)"/></g><g class="h-spark"><circle cx="30" cy="60" r="4" fill="#fff"/><circle cx="172" cy="52" r="5" fill="{accent}"/><circle cx="182" cy="168" r="3.5" fill="#fff"/><circle cx="18" cy="176" r="3" fill="{accent}"/></g>"##
            ));
        }
    }
    let cheeks = if hero.species == Species::Robot {
        String::new()
    } else {
        r##"<ellipse class="h-cheek" cx="58" cy="136" rx="10" ry="6" fill="#ff7aa2" opacity=".55"/><ellipse class="h-cheek" cx="142" cy="136" rx="10" ry="6" fill="#ff7aa2" opacity=".55"/>"##.to_owned()
    };
    // Each hero's accessory, and a little fur.
    let fur = darker(body);
    let accessory = match hero.species {
        Species::Fox => format!(
            r##"<path d="M38 96 Q100 70 162 96" stroke="#6b3a1e" stroke-width="7" fill="none"/><g class="h-goggles"><circle cx="82" cy="80" r="12" fill="#b8742a" stroke="{INK}" stroke-width="2.5"/><circle cx="118" cy="80" r="12" fill="#b8742a" stroke="{INK}" stroke-width="2.5"/><circle cx="82" cy="80" r="8" fill="url(#zm-glass)"/><circle cx="118" cy="80" r="8" fill="url(#zm-glass)"/><circle cx="79" cy="77" r="2.5" fill="#fff"/><circle cx="115" cy="77" r="2.5" fill="#fff"/><rect x="94" y="77" width="12" height="5" rx="2" fill="#6b3a1e"/></g>"##
        ),
        Species::Rabbit => format!(
            r##"<g class="h-bow"><path d="M118 70 L98 58 L100 80 Z M118 70 L138 58 L136 80 Z" fill="#ff5fa2" stroke="{INK}" stroke-width="2.5" stroke-linejoin="round"/><circle cx="118" cy="70" r="6" fill="#ff8fc0" stroke="{INK}" stroke-width="2.5"/><path d="M104 64 L108 72 M132 64 L128 72" stroke="#fff" stroke-width="2" opacity=".6"/></g>"##
        ),
        Species::Panda => format!(
            r##"<path d="M100 166 L84 157 L84 175 Z M100 166 L116 157 L116 175 Z" fill="#4a8fff" stroke="{INK}" stroke-width="2.5" stroke-linejoin="round"/><circle cx="100" cy="166" r="5" fill="#2d6fe0" stroke="{INK}" stroke-width="2"/><circle cx="90" cy="162" r="1.6" fill="#fff"/><circle cx="110" cy="170" r="1.6" fill="#fff"/>"##
        ),
        Species::Monster => format!(
            r##"<path d="M68 72 Q100 36 132 72 Z" fill="#ff5fa2" stroke="{INK}" stroke-width="2.5"/><path d="M84 66 Q100 44 116 66" stroke="#ffd23f" stroke-width="6" fill="none"/><path d="M62 72 L138 72" stroke="{INK}" stroke-width="5" stroke-linecap="round"/><rect x="98" y="40" width="4" height="12" fill="{INK}"/><g class="h-propeller" style="transform-origin:100px 40px"><ellipse cx="88" cy="40" rx="12" ry="3.5" fill="#6ec3ff" stroke="{INK}" stroke-width="2"/><ellipse cx="112" cy="40" rx="12" ry="3.5" fill="#4fd8b0" stroke="{INK}" stroke-width="2"/></g>"##
        ),
        Species::Cat => format!(
            r##"<g class="h-hat"><ellipse cx="100" cy="74" rx="52" ry="10" fill="#c9a26b" stroke="{INK}" stroke-width="2.5"/><path d="M70 74 Q72 44 100 42 Q128 44 130 74 Z" fill="#d9b47a" stroke="{INK}" stroke-width="2.5"/><path d="M71 66 Q100 70 129 66 L130 74 Q100 78 70 74 Z" fill="#e63946"/><path d="M84 52 Q92 47 100 48" stroke="#fff" stroke-width="3" fill="none" opacity=".5"/></g>"##
        ),
        Species::Night => format!(
            r##"<path d="M100 164 m-7 0 a8 8 0 1 0 12 -7 a6 6 0 1 1 -12 7 Z" fill="#ffe66d" stroke="{INK}" stroke-width="2"/><path d="M80 152 Q100 160 120 152" stroke="#ffe66d" stroke-width="2" fill="none"/>"##
        ),
        Species::Robot => format!(
            r##"<circle cx="44" cy="80" r="4" fill="#cfd6ff" stroke="{INK}" stroke-width="2"/><circle cx="156" cy="80" r="4" fill="#cfd6ff" stroke="{INK}" stroke-width="2"/><circle cx="44" cy="176" r="4" fill="#cfd6ff" stroke="{INK}" stroke-width="2"/><circle cx="156" cy="176" r="4" fill="#cfd6ff" stroke="{INK}" stroke-width="2"/><path d="M42 120 L52 120 M42 128 L52 128 M42 136 L52 136 M148 120 L158 120 M148 128 L158 128 M148 136 L158 136" stroke="{INK}" stroke-width="2.5" stroke-linecap="round" opacity=".6"/>"##
        ),
        Species::Magic => format!(
            r##"<g class="h-wand"><path d="M168 156 L186 108" stroke="#8b5a2b" stroke-width="5" stroke-linecap="round"/><path d="M186 108 l4 -10 4 10 10 1 -8 6 3 10 -9 -6 -9 6 3 -10 -8 -6 Z" transform="translate(-4 -4)" fill="#ffd23f" stroke="{INK}" stroke-width="2"/><circle cx="196" cy="96" r="3" fill="#fff"/><circle cx="176" cy="96" r="2" fill="#fff"/></g>"##
        ),
    };
    let fur_marks = match hero.species {
        Species::Fox | Species::Cat | Species::Rabbit | Species::Panda => format!(
            r##"<path d="M40 118 l6 4 -2 -7 7 3 -1 -6" stroke="{fur}" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/><path d="M160 118 l-6 4 2 -7 -7 3 1 -6" stroke="{fur}" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>"##
        ),
        _ => String::new(),
    };
    if hero.species == Species::Night {
        back.insert_str(0, r##"<g class="h-cape"><path d="M60 110 Q20 170 44 200 Q72 186 100 198 Q128 186 156 200 Q180 170 140 110 Z" fill="#3b2a8c"/><path d="M60 110 Q40 160 56 192" stroke="#8f82ff" stroke-width="3" fill="none" opacity=".6"/></g>"##);
    }
    front.push_str(&fur_marks);
    front.push_str(&accessory);
    let tuft = match hero.species {
        Species::Fox | Species::Cat | Species::Monster | Species::Magic => format!(
            r##"<path class="h-tuft" d="M88 70 Q92 52 100 62 Q104 48 112 64 Q118 58 116 72 Z" fill="url(#zm-b-{id})" stroke="{outline}" stroke-width="3" stroke-linejoin="round"/>"##
        ),
        _ => String::new(),
    };
    let brows = match hero.species {
        Species::Robot | Species::Monster => String::new(),
        _ => format!(
            r##"<path d="M66 94 Q76 88 86 93" stroke="{outline}" stroke-width="3.5" fill="none" stroke-linecap="round"/><path d="M114 93 Q124 88 134 94" stroke="{outline}" stroke-width="3.5" fill="none" stroke-linecap="round"/>"##
        ),
    };
    let mouth = match hero.species {
        Species::Monster | Species::Night | Species::Robot => String::new(),
        _ => format!(
            r##"<path class="h-mouth" d="M89 139 Q100 156 111 139 Q100 144 89 139 Z" fill="#5a1f3d" stroke="{INK}" stroke-width="2.5" stroke-linejoin="round"/><path d="M94 146 Q100 151 106 146 Q100 143 94 146 Z" fill="#ff7aa2"/>"##
        ),
    };
    format!(
        concat!(
            r##"<svg class="hero-svg hero-svg--{id}" viewBox="0 0 200 220" role="img" aria-label="{name}" xmlns="http://www.w3.org/2000/svg">"##,
            r##"<ellipse class="h-shadow" cx="100" cy="208" rx="50" ry="8" fill="{INK}" opacity=".18"/>"##,
            r##"<g class="h-rig"><g stroke="{outline}" stroke-width="3" stroke-linejoin="round">{back}</g>"##,
            r##"<g class="h-foot h-foot--l"><ellipse cx="76" cy="190" rx="18" ry="12" fill="{feet}" stroke="{outline}" stroke-width="3"/><path d="M60 193 Q76 203 92 193" stroke="#fff" stroke-width="4" fill="none" stroke-linecap="round"/><circle cx="70" cy="185" r="3" fill="#fff" opacity=".5"/></g>"##,
            r##"<g class="h-foot h-foot--r"><ellipse cx="124" cy="190" rx="18" ry="12" fill="{feet}" stroke="{outline}" stroke-width="3"/><path d="M108 193 Q124 203 140 193" stroke="#fff" stroke-width="4" fill="none" stroke-linecap="round"/><circle cx="118" cy="185" r="3" fill="#fff" opacity=".5"/></g>"##,
            r##"{body_shape}"##,
            r##"<ellipse class="h-shade" cx="100" cy="150" rx="64" ry="44" fill="url(#zm-shade)"/><ellipse class="h-shine" cx="74" cy="92" rx="34" ry="24" fill="url(#zm-shine)"/>"##,
            r##"<g class="h-arm h-arm--l"><ellipse cx="38" cy="140" rx="12" ry="19" fill="{limbs}" stroke="{outline}" stroke-width="3"/><ellipse cx="35" cy="133" rx="4" ry="6" fill="#fff" opacity=".35"/></g>"##,
            r##"<g class="h-arm h-arm--r"><ellipse cx="162" cy="140" rx="12" ry="19" fill="{limbs}" stroke="{outline}" stroke-width="3"/><ellipse cx="159" cy="133" rx="4" ry="6" fill="#fff" opacity=".35"/></g>"##,
            r##"{tuft}<g class="h-face">{brows}{eyes}{cheeks}{mouth}{front}</g>"##,
            r##"<g class="h-fx"><path d="M100 8 l4 10 10 4 -10 4 -4 10 -4 -10 -10 -4 10 -4Z" fill="#ffd23f"/><circle cx="40" cy="30" r="5" fill="#ff5fa2"/><circle cx="168" cy="26" r="6" fill="#6ec3ff"/></g>"##,
            r##"</g></svg>"##,
        ),
        id = hero.id,
        name = hero.name,
        outline = outline,
        tuft = tuft,
        brows = brows,
        INK = INK,
        back = back,
        feet = feet,
        body_shape = body_shape,
        limbs = limbs,
        eyes = eyes,
        cheeks = cheeks,
        mouth = mouth,
        front = front,
    )
}

fn default_eyes() -> String {
    let eye = |x: f32| {
        format!(
            r##"<ellipse cx="{x}" cy="114" rx="12" ry="15" fill="url(#zm-eye)"/><path d="M{} 121 Q{x} 127 {} 121" stroke="#9f86ff" stroke-width="2" fill="none" opacity=".8"/><circle cx="{}" cy="107" r="5" fill="#fff"/><circle cx="{}" cy="120" r="2.2" fill="#fff"/>"##,
            x - 7.0,
            x + 7.0,
            x + 4.0,
            x - 4.0
        )
    };
    format!(r##"<g class="h-eye">{}{}</g>"##, eye(78.0), eye(122.0))
}

/// The gradients that give every hero its rounded, clay-like volume (a highlight and a
/// shade), written once per page and shared by all the hero drawings.
pub fn shading_defs() -> String {
    let mut heroes = String::new();
    for hero in &HEROES {
        heroes.push_str(&format!(
            r##"<radialGradient id="zm-b-{}" cx=".36" cy=".3" r=".78"><stop offset="0" stop-color="{}"/><stop offset=".55" stop-color="{}"/><stop offset="1" stop-color="{}"/></radialGradient>"##,
            hero.id,
            lighter(hero.colors.0),
            hero.colors.0,
            darker(hero.colors.0)
        ));
    }
    let base = r##"<svg class="zm-defs" width="0" height="0" aria-hidden="true" focusable="false" xmlns="http://www.w3.org/2000/svg"><defs><radialGradient id="zm-shine" cx=".45" cy=".4" r=".6"><stop offset="0" stop-color="#fff" stop-opacity=".75"/><stop offset=".55" stop-color="#fff" stop-opacity=".18"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient><radialGradient id="zm-shade" cx=".5" cy=".85" r=".7"><stop offset="0" stop-color="#2b2440" stop-opacity=".28"/><stop offset=".6" stop-color="#2b2440" stop-opacity=".08"/><stop offset="1" stop-color="#2b2440" stop-opacity="0"/></radialGradient><radialGradient id="zm-eye" cx=".45" cy=".35" r=".7"><stop offset="0" stop-color="#5b3fb8"/><stop offset=".6" stop-color="#2b1a5e"/><stop offset="1" stop-color="#140a2e"/></radialGradient><filter id="zm-blur"><feGaussianBlur stdDeviation="6"/></filter>"##;
    format!(
        "{}{heroes}{}</defs></svg>",
        base.trim_end_matches("</defs></svg>"),
        crate::scenes::sky_defs()
    )
}

/// A lighter tint of a `#rrggbb` color.
pub fn lighter(hex: &str) -> String {
    let hex = hex.trim_start_matches('#');
    let channel =
        |i: usize| u8::from_str_radix(hex.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128);
    let up = |c: u8| (f32::from(c) + (255.0 - f32::from(c)) * 0.45) as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        up(channel(0)),
        up(channel(2)),
        up(channel(4))
    )
}

/// A darker shade of a `#rrggbb` color.
pub fn darker(hex: &str) -> String {
    let hex = hex.trim_start_matches('#');
    let channel =
        |i: usize| u8::from_str_radix(hex.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128);
    let dim = |c: u8| (f32::from(c) * 0.72) as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        dim(channel(0)),
        dim(channel(2)),
        dim(channel(4))
    )
}

/// A hero by id (`zippy`…).
pub fn hero(id: &str) -> Option<&'static Hero> {
    HEROES.iter().find(|h| h.id == id)
}

/// The mystery silhouette of a hero still to come.
pub fn mystery_svg() -> String {
    r##"<svg class="hero-svg hero-svg--mystery" viewBox="0 0 200 220" role="img" aria-label="?" xmlns="http://www.w3.org/2000/svg"><ellipse class="h-shadow" cx="100" cy="208" rx="50" ry="8" fill="#000" opacity=".15"/><g class="h-rig"><ellipse cx="76" cy="190" rx="17" ry="11" fill="#3d2e6b"/><ellipse cx="124" cy="190" rx="17" ry="11" fill="#3d2e6b"/><path d="M58 92 L64 40 L96 74 Z M142 92 L136 40 L104 74 Z" fill="#3d2e6b"/><ellipse cx="100" cy="128" rx="66" ry="62" fill="#3d2e6b"/><text x="100" y="150" text-anchor="middle" font-size="72" font-weight="700" fill="#ffd23f" font-family="Fredoka, sans-serif">?</text></g></svg>"##.to_owned()
}

/// The ZOOMORA logo: the word with a speed trail, as an inline SVG.
pub fn logo_svg(class: &str) -> String {
    format!(
        r##"<svg class="{class}" viewBox="0 0 320 64" role="img" aria-label="ZOOMORA" xmlns="http://www.w3.org/2000/svg"><g class="logo-trail" fill="#ffd23f"><rect x="0" y="20" width="26" height="6" rx="3"/><rect x="6" y="32" width="20" height="6" rx="3" fill="#ff5fa2"/><rect x="12" y="44" width="14" height="6" rx="3" fill="#6ec3ff"/></g><text x="34" y="52" font-family="Fredoka, Nunito, sans-serif" font-weight="700" font-size="52" textLength="268" lengthAdjust="spacingAndGlyphs" fill="currentColor">ZOOMORA</text><circle class="logo-dot" cx="310" cy="14" r="7" fill="#ff5fa2"/></svg>"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hero_has_its_svg() {
        for hero in &HEROES {
            let svg = hero_svg(hero);
            assert!(svg.starts_with("<svg"), "{}", hero.id);
            assert!(svg.ends_with("</svg>"));
            assert!(svg.contains("h-eye") && svg.contains("h-rig"));
            assert_eq!(svg.matches("<svg").count(), 1);
        }
        assert_eq!(darker("#ffffff"), "#b7b7b7");
        assert!(hero("lumi").is_some());
    }
}
