
// Plain-language physical-accessibility check of a place. Pure, testable.
#[derive(Clone, Debug)]
pub struct Place {
    pub name: String, pub step_free: bool, pub ramp_slope_pct: f64, pub door_width_cm: f64,
    pub accessible_toilet: bool, pub tactile_paving: bool, pub handrails: bool,
    pub elevator_or_ground: bool, pub reserved_parking: bool, pub counter_height_cm: f64,
    pub clear_signage: bool,
}
impl Default for Place {
    fn default() -> Self { Place { name: "Community library".into(), step_free: true, ramp_slope_pct: 6.0,
        door_width_cm: 86.0, accessible_toilet: true, tactile_paving: false, handrails: true,
        elevator_or_ground: true, reserved_parking: true, counter_height_cm: 78.0, clear_signage: true } }
}
#[derive(Clone, Debug)]
pub struct Assessment { pub score: i64, pub grade: &'static str,
    pub categories: Vec<(&'static str, i64)>, pub barriers: Vec<&'static str>, pub strengths: Vec<&'static str> }

pub fn assess(p: &Place) -> Assessment {
    let mut score = 0.0f64; let mut barriers = Vec::new(); let mut strengths = Vec::new();
    // arrival: parking 6 + step-free 18 + ramp 14
    let mut arrival = 0.0;
    if p.reserved_parking { arrival += 6.0; strengths.push("parking"); } else { barriers.push("parking"); }
    if p.step_free { arrival += 18.0; strengths.push("step_free"); } else { barriers.push("steps"); }
    if p.ramp_slope_pct <= 0.0 { arrival += 14.0; }
    else if p.ramp_slope_pct <= 8.33 { arrival += 14.0; strengths.push("ramp_gentle"); }
    else if p.ramp_slope_pct <= 12.0 { arrival += 7.0; barriers.push("ramp_steepish"); }
    else { barriers.push("ramp_steep"); }
    // circulation: door 14 + elevator/ground 10 + handrails 8
    let mut circulation = 0.0;
    if p.door_width_cm >= 80.0 { circulation += 14.0; strengths.push("door_wide"); }
    else if p.door_width_cm >= 70.0 { circulation += 8.0; barriers.push("door_narrowish"); }
    else { barriers.push("door_narrow"); }
    if p.elevator_or_ground { circulation += 10.0; strengths.push("no_stairs_inside"); } else { barriers.push("stairs_inside"); }
    if p.handrails { circulation += 8.0; } else { barriers.push("no_handrails"); }
    // services: toilet 12 + tactile 8 + counter 5 + signage 5
    let mut services = 0.0;
    if p.accessible_toilet { services += 12.0; strengths.push("toilet"); } else { barriers.push("no_toilet"); }
    if p.tactile_paving { services += 8.0; } else { barriers.push("no_tactile"); }
    if p.counter_height_cm <= 85.0 { services += 5.0; } else { barriers.push("counter_high"); }
    if p.clear_signage { services += 5.0; strengths.push("signage"); } else { barriers.push("signage_weak"); }
    score += arrival + circulation + services;
    let pct = |v: f64, max: f64| ((v / max) * 100.0).round() as i64;
    let s = score.round() as i64;
    let grade = if s >= 85 { "welcoming" } else if s >= 65 { "mostly_accessible" }
        else if s >= 40 { "partial" } else { "hard_to_use" };
    Assessment { score: s, grade,
        categories: vec![("arrival", pct(arrival, 38.0)), ("circulation", pct(circulation, 32.0)), ("services", pct(services, 30.0))],
        barriers, strengths }
}

pub fn msg(code: &str, lang: &str) -> &'static str {
    match (code, lang) {
        ("parking","pt")=>"Vaga reservada perto da entrada", ("parking","es")=>"Estacionamiento reservado cerca de la entrada",
        ("parking",_)=>"Reserved parking near the entrance",
        ("step_free","pt")=>"Entrada sem degraus: dá para entrar com cadeira de rodas, andador ou carrinho",
        ("step_free","es")=>"Entrada sin escalones: se puede entrar con silla de ruedas, andador o carrito",
        ("step_free",_)=>"Step-free entrance: wheelchairs, walkers and strollers can get in",
        ("ramp_gentle","pt")=>"Rampa suave, dentro do limite confortável (até 8,33%)",
        ("ramp_gentle","es")=>"Rampa suave, dentro del límite cómodo (hasta 8,33%)",
        ("ramp_gentle",_)=>"Gentle ramp, within the comfortable limit (up to 8.33%)",
        ("door_wide","pt")=>"Portas largas (80 cm ou mais)", ("door_wide","es")=>"Puertas anchas (80 cm o más)",
        ("door_wide",_)=>"Wide doors (80 cm or more)",
        ("no_stairs_inside","pt")=>"Sem escada obrigatória lá dentro (térreo ou elevador)",
        ("no_stairs_inside","es")=>"Sin escalera obligatoria dentro (planta baja o ascensor)",
        ("no_stairs_inside",_)=>"No mandatory stairs inside (ground floor or lift)",
        ("toilet","pt")=>"Banheiro acessível", ("toilet","es")=>"Baño accesible", ("toilet",_)=>"Accessible toilet",
        ("signage","pt")=>"Sinalização clara e grande", ("signage","es")=>"Señalización clara y grande",
        ("signage",_)=>"Clear, large signage",
        ("steps","pt")=>"Há degraus na entrada — barreira para cadeira de rodas",
        ("steps","es")=>"Hay escalones en la entrada — barrera para silla de ruedas",
        ("steps",_)=>"Steps at the entrance — a barrier for wheelchairs",
        ("ramp_steepish","pt")=>"Rampa um pouco íngreme (acima de 8,33%): exige esforço e ajuda",
        ("ramp_steepish","es")=>"Rampa algo empinada (más de 8,33%): exige esfuerzo y ayuda",
        ("ramp_steepish",_)=>"Ramp a bit steep (over 8.33%): takes effort and help",
        ("ramp_steep","pt")=>"Rampa muito íngreme (acima de 12%): risco de tombar para trás",
        ("ramp_steep","es")=>"Rampa muy empinada (más de 12%): riesgo de volcar hacia atrás",
        ("ramp_steep",_)=>"Ramp very steep (over 12%): risk of tipping backwards",
        ("door_narrowish","pt")=>"Porta estreita (70–79 cm): cadeiras largas podem não passar",
        ("door_narrowish","es")=>"Puerta estrecha (70–79 cm): sillas anchas pueden no pasar",
        ("door_narrowish",_)=>"Narrow door (70–79 cm): wide wheelchairs may not fit",
        ("door_narrow","pt")=>"Porta muito estreita (menos de 70 cm)",
        ("door_narrow","es")=>"Puerta muy estrecha (menos de 70 cm)",
        ("door_narrow",_)=>"Very narrow door (under 70 cm)",
        ("stairs_inside","pt")=>"Escada obrigatória lá dentro, sem elevador",
        ("stairs_inside","es")=>"Escalera obligatoria dentro, sin ascensor",
        ("stairs_inside",_)=>"Mandatory stairs inside, no lift",
        ("no_handrails","pt")=>"Sem corrimãos em rampas/escadas",
        ("no_handrails","es")=>"Sin pasamanos en rampas/escaleras",
        ("no_handrails",_)=>"No handrails on ramps/stairs",
        ("no_toilet","pt")=>"Sem banheiro acessível", ("no_toilet","es")=>"Sin baño accesible",
        ("no_toilet",_)=>"No accessible toilet",
        ("no_tactile","pt")=>"Sem piso tátil para pessoas cegas ou com baixa visão",
        ("no_tactile","es")=>"Sin pavimento táctil para personas ciegas o con baja visión",
        ("no_tactile",_)=>"No tactile paving for blind or low-vision people",
        ("counter_high","pt")=>"Balcão alto demais (acima de 85 cm) para quem está sentado",
        ("counter_high","es")=>"Mostrador demasiado alto (más de 85 cm) para quien está sentado",
        ("counter_high",_)=>"Counter too high (over 85 cm) for a seated person",
        ("signage_weak","pt")=>"Sinalização fraca ou pequena",
        ("signage_weak","es")=>"Señalización débil o pequeña",
        ("signage_weak",_)=>"Weak or small signage",
        _=>"—",
    }
}
pub fn grade_label(grade: &str, lang: &str) -> &'static str {
    match (grade, lang) {
        ("welcoming","pt")=>"Lugar acolhedor", ("welcoming","es")=>"Lugar acogedor", ("welcoming",_)=>"Welcoming place",
        ("mostly_accessible","pt")=>"Quase lá: acessível na maior parte", ("mostly_accessible","es")=>"Casi: accesible en su mayor parte",
        ("mostly_accessible",_)=>"Almost there: mostly accessible",
        ("partial","pt")=>"Acessibilidade parcial", ("partial","es")=>"Accesibilidad parcial", ("partial",_)=>"Partial accessibility",
        (_,"pt")=>"Difícil de usar", (_,"es")=>"Difícil de usar", _=>"Hard to use",
    }
}
pub fn cat_label(cat: &str, lang: &str) -> &'static str {
    match (cat, lang) {
        ("arrival","pt")=>"Chegada", ("arrival","es")=>"Llegada", ("arrival",_)=>"Arrival",
        ("circulation","pt")=>"Circulação", ("circulation","es")=>"Circulación", ("circulation",_)=>"Circulation",
        (_,"pt")=>"Serviços", (_,"es")=>"Servicios", _=>"Services",
    }
}
