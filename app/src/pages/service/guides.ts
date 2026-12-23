// Resetting the service reminder with the car's own buttons and menus. Every
// entry comes from the owner's manual of the maker or from a service sheet
// filed with the US authority NHTSA, and names it. Only the facts were taken
// (which button, how long, in which order), the wording is my own.
//
// Rules for a new entry:
//  - the source shows every step to the end, nothing is filled in by guessing;
//  - `years` holds only the years or editions the source itself names, an
//    empty list when it names none;
//  - no forums, no reset collections, no workshop manuals;
//  - makers that send the owner to the workshop go into WORKSHOP_ONLY.
//
// Names of buttons and menus stand here as printed in the English source. A
// name with "@" is a description and gets translated (labels.ts).

export type Market = "europe" | "usa" | "canada" | "north-america" | "world";
export type Resets = "service" | "oil" | "inspection" | "either" | "both";

export type Step =
  | readonly [
      | "off"
      | "on"
      | "start-press"
      | "start-hold"
      | "keep-on"
      | "keep-start"
      | "release"
      | "hold-till-question"
      | "hazard-on"
      | "hazard-off"
      | "countdown"
      | "stays"
      | "oil-next"
      | "pedals"
      | "pedals-done"
      | "lamp"
      | "percent"
      | "follow"
      | "turn-right"
      | "normal"
      | "pull"
      | "pull-again",
    ]
  | readonly [
      "hold" | "within" | "menu" | "or-menu" | "confirm" | "message" | "questions" | "press" | "go-to" | "hold-few" | "oil-again" | "choose",
      string,
    ]
  | readonly ["hold-sec" | "hold-min" | "hold-again", string, number]
  | readonly ["gas", number, number];

export type NoteId = "fixed" | "battery" | "retry" | "due" | "audi" | "workshop" | "flexible";

export interface Way {
  resets: Resets;
  // How to tell this variant from another one of the same car.
  look?: string;
  steps: readonly Step[];
  notes?: readonly NoteId[];
}

export interface CarOfSource {
  brand: string;
  model: string;
  // Name of the generation in the vehicle catalogue.
  generation: string;
  years: readonly number[];
  market?: Market;
  sources: readonly string[];
}

export interface MenuGuide extends CarOfSource {
  market: Market;
  way: Way;
}

export interface WorkshopOnly extends CarOfSource {
  // The manual prints a way for the owner and advises against using it.
  advisedAgainst?: boolean;
}

// --- The ways ------------------------------------------------------------------------

const vwClock: Way = {
  resets: "service",
  steps: [["off"], ["hold", "0.0"], ["keep-on"], ["release"], ["within", "@clock"], ["normal"]],
};
const vwText: Way = {
  resets: "service",
  look: "@text-menu",
  steps: [["menu", "Settings > Service > Reset"], ["press", "OK"], ["confirm", "OK"]],
};
const vwBasic: Way = {
  resets: "service",
  look: "@no-text-menu",
  steps: [["off"], ["hold", "0.0/SET"], ["keep-on"], ["release"], ["within", "@squares"], ["normal"]],
};
const vwPremiumOil: Way = {
  resets: "oil",
  look: "@text-menu",
  steps: [["off"], ["hold", "0.0/SET"], ["keep-on"], ["release"], ["message", "@ok-reset"]],
};
const vwBasicOil: Way = {
  resets: "oil",
  look: "@no-text-menu",
  steps: [["off"], ["hold", "0.0/SET"], ["keep-on"], ["release"], ["within", "@squares"]],
};
const vwPremiumInspection: Way = {
  resets: "inspection",
  look: "@text-menu",
  steps: [["off"], ["hazard-on"], ["hold", "0.0/SET"], ["keep-on"], ["release"], ["message", "@ok-reset"], ["hazard-off"]],
};
const vwBasicInspection: Way = {
  resets: "inspection",
  look: "@no-text-menu",
  steps: [["off"], ["hazard-on"], ["hold", "0.0/SET"], ["keep-on"], ["release"], ["within", "@squares"], ["hazard-off"]],
};
const vwQuestions: Way = {
  resets: "either",
  look: "@analogue",
  steps: [["off"], ["hold", "0.0"], ["keep-on"], ["release"], ["questions", "0.0"]],
};
const vwHoldOn: Way = {
  resets: "either",
  look: "@analogue",
  steps: [["off"], ["hold", "0.0"], ["keep-on"], ["hold-till-question"], ["questions", "0.0"]],
  notes: ["fixed"],
};
const vwDigital: Way = {
  resets: "either",
  look: "@digital",
  steps: [["on"], ["hold", "@ok-wheel"], ["go-to", "Range"], ["hold-sec", "@ok-wheel", 4], ["choose", "OK"], ["confirm", "OK"]],
};
const touareg: Way = {
  resets: "oil",
  look: "@screen",
  steps: [["on"], ["press", "CAR"], ["menu", "Service > Reset oil change interval"], ["confirm", "Reset"]],
};

const audiMenu = (path: string, other?: string): Way => ({
  resets: "oil",
  steps: other === undefined ? [["menu", path]] : [["menu", path], ["or-menu", other]],
  notes: ["audi"],
});
const AUDI_OLD = "CAR > Service interval display > Reset oil change interval";
const AUDI_SYSTEMS = "CAR > Systems > Service interval display > Reset oil change interval";
const AUDI_CHECKS = "CAR > Car systems > Servicing & checks > Reset oil change interval";
const AUDI_INTERVALS = "CAR > Car systems > Servicing & checks > Service intervals > Reset oil change interval";
const AUDI_8V = "MENU > Car > Systems > Service & control > Service intervals > Reset oil change interval";
const audiKnob: Way = { resets: "oil", steps: [["on"], ["pull"], ["pull-again"]] };

const seatKnob: Way = {
  resets: "service",
  steps: [["off"], ["hold", "@trip"], ["keep-on"], ["release"], ["turn-right"], ["normal"]],
  notes: ["due", "workshop"],
};
const seatKnobHeld: Way = {
  resets: "service",
  steps: [["off"], ["hold", "@trip"], ["keep-on"], ["turn-right"], ["normal"]],
  notes: ["fixed", "workshop"],
};
const seatSquares: Way = {
  resets: "oil",
  steps: [["off"], ["hold", "0.0/SET"], ["keep-on"], ["release"], ["within", "@squares"]],
  notes: ["fixed", "workshop"],
};
const seatSame: Way = {
  resets: "service",
  look: "@analogue",
  steps: [["off"], ["hold", "0.0/SET"], ["keep-on"], ["release"], ["within", "0.0/SET"]],
  notes: ["fixed", "workshop"],
};
const seatDigital: Way = {
  resets: "service",
  look: "@digital",
  steps: [["go-to", "Driving data > Range"], ["hold-sec", "@ok-wheel", 4], ["menu", "Service"], ["follow"]],
  notes: ["workshop"],
};
const seatLeon4: Way = {
  resets: "either",
  look: "@analogue",
  steps: [["go-to", "Range"], ["hold-sec", "@ok-wheel", 4], ["choose", "OK"], ["confirm", "OK"]],
  notes: ["workshop"],
};

const opelLever: Way = {
  resets: "oil",
  look: "@lever",
  steps: [["on"], ["menu", "MENU > Vehicle Information Menu"], ["go-to", "Remaining Oil Life"], ["press", "@set-clr"]],
  notes: ["workshop"],
};
const opelLeverHeld: Way = {
  resets: "oil",
  look: "@lever",
  steps: [["on"], ["menu", "MENU > Vehicle Information Menu"], ["go-to", "Remaining Oil Life"], ["hold-few", "@set-clr"], ["percent"]],
  notes: ["workshop"],
};
const opelSettings: Way = {
  resets: "oil",
  look: "@lever",
  steps: [["on"], ["menu", "MENU > Settings Menu"], ["go-to", "Remaining Oil Life"], ["hold-few", "@set-clr"]],
  notes: ["workshop"],
};
const opelBase: Way = {
  resets: "oil",
  look: "@lever",
  steps: [["on"], ["press", "MENU"], ["go-to", "Remaining Oil Life"], ["hold-few", "@set-clr"]],
  notes: ["workshop"],
};
const opelWheel: Way = {
  resets: "oil",
  look: "@wheel",
  steps: [["on"], ["menu", "Info Menu > Remaining Oil Life > Reset"], ["hold-few", "@tick"]],
  notes: ["workshop"],
};

const fordPedals: Way = { resets: "oil", steps: [["on"], ["start-hold"], ["pedals"], ["pedals-done"], ["off"]] };
const fordPedalsKey: Way = { resets: "oil", steps: [["on"], ["pedals"], ["pedals-done"], ["off"]] };
const fordSetup: Way = {
  resets: "oil",
  steps: [["press", "SETUP"], ["go-to", "OIL LIFE XXX% HOLD RESET = NEW"], ["hold-sec", "RESET", 2], ["percent"]],
};

const renaultOk: Way = {
  resets: "both",
  steps: [["on"], ["go-to", "Mileage before service"], ["hold-sec", "OK", 10], ["stays"], ["oil-next"]],
};
const renaultKeys: Way = {
  resets: "both",
  steps: [
    ["on"],
    ["go-to", "Mileage before service / SERVICE INTERVALS"],
    ["hold-sec", "@display-keys", 5],
    ["hold-sec", "@display-keys", 10],
    ["stays"],
    ["oil-again", "@display-keys"],
  ],
};
const renaultMegane: Way = {
  resets: "both",
  steps: [
    ["on"],
    ["go-to", "Service Intervals"],
    ["hold-sec", "OK", 5],
    ["hold-sec", "@display-keys", 10],
    ["stays"],
    ["oil-again", "@display-keys"],
  ],
};
const renaultScenic: Way = {
  resets: "both",
  steps: [
    ["on"],
    ["go-to", "Mileage before next service"],
    ["hold-sec", "@display-keys", 5],
    ["hold-sec", "@display-keys", 10],
    ["stays"],
    ["oil-next"],
  ],
};
const daciaSpring: Way = {
  resets: "service",
  steps: [["go-to", "Service interval"], ["hold-sec", "@display-keys", 10], ["stays"]],
};

// Peugeot, Citroën and DS: the same countdown everywhere, on another button.
const psa = (button: string): Way => ({
  resets: "service",
  steps: [["off"], ["hold", button], ["keep-on"], ["countdown"]],
  notes: ["battery"],
});
const psaStart: Way = {
  resets: "service",
  steps: [["off"], ["hold", "@light-lever"], ["keep-start"], ["countdown"]],
  notes: ["battery"],
};
const psaTrip = psa("@trip");
const psaLight = psa("@light-lever");
const psaWiper = psa("@wiper-lever");
const psaSpanner = psa("@spanner");
const psaService = psa("@service-key");
// The Opel built on the same base; its manual says nothing about the battery.
const opelL: Way = { resets: "service", steps: [["off"], ["hold", "@light-lever"], ["keep-on"], ["countdown"]] };

const nissan = (item: string): Way => ({
  resets: "oil",
  steps: [["on"], ["menu", `Settings > Maintenance > ${item}`], ["follow"]],
});

const mazda = (button: string, notes: readonly NoteId[]): Way => ({
  resets: "oil",
  steps: [["off"], ["hold", button], ["keep-on"], ["lamp"]],
  notes,
});
const mazdaScreen = (tab: string, resets: Resets): Way => ({
  resets,
  look: "@screen",
  steps: [["menu", `Applications > Vehicle Status Monitor > Maintenance > ${tab} > Reset`]],
});

const koreaTwice: Way = { resets: "service", steps: [["hold-min", "RESET", 5], ["hold-again", "RESET", 1]] };
const kiaMenu = (path: string): Way => ({ resets: "service", steps: [["menu", path]] });

const hondaKnob: Way = {
  resets: "oil",
  look: "@no-text-menu",
  steps: [["on"], ["go-to", "Engine Oil Life"], ["hold-min", "@select-knob", 10], ["hold-again", "@select-knob", 5], ["percent"]],
};
const hondaMenu: Way = {
  resets: "oil",
  look: "@text-menu",
  steps: [["on"], ["menu", "Maintenance Info. > SEL/RESET > Reset > SEL/RESET"], ["percent"]],
};
const civicWheel: Way = {
  resets: "either",
  look: "Color Audio",
  steps: [["on"], ["press", "@info-key"], ["hold-sec", "ENTER", 10], ["choose", "ENTER"]],
};
const civicScreen: Way = {
  resets: "either",
  look: "Display Audio",
  steps: [["on"], ["menu", "HOME > Settings > Vehicle > Maintenance Info > Reset"]],
};

const fcaPedal = (times: number, look?: string): Way => ({
  resets: "oil",
  look,
  steps: [["start-press"], ["gas", times, 10], ["off"]],
  notes: ["retry"],
});
const jeepDisplay: Way = {
  resets: "oil",
  steps: [["start-press"], ["menu", "Vehicle Info > Oil Life"], ["hold-few", "OK"], ["percent"]],
  notes: ["retry"],
};

const gmPedal: Way = {
  resets: "oil",
  steps: [["on"], ["go-to", "OIL LIFE REMAINING"], ["gas", 3, 5], ["percent"]],
};
const gmPedalFirst: Way = {
  resets: "oil",
  steps: [["on"], ["gas", 3, 5], ["go-to", "OIL LIFE REMAINING"], ["percent"]],
};

// --- The cars ------------------------------------------------------------------------

const span = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, i) => from + i);
const nhtsa = (...ids: string[]) => ids.map((id) => `https://static.nhtsa.gov/odi/tsbs/${id}.pdf`);

type Row = readonly [model: string, generation: string, years: readonly number[], way: Way, sources: readonly string[]];
const cars = (brand: string, market: Market, rows: readonly Row[]): MenuGuide[] =>
  rows.map(([model, generation, years, way, sources]) => ({ brand, market, model, generation, years, way, sources }));

const VW = (n: number) => nhtsa(`2019/MC-${n}-0001`);
const AUDI = (from: number, ...more: number[]) => nhtsa(...[from, ...more].map((n) => `2015/MC-${n}-9999`));
const SEAT = "https://www.seat.com/datamanual-manual/";
const SEAT_UK = "https://www.seat.co.uk/datamanual-manual/";
const VAUXHALL = "https://www.vauxhall.co.uk/content/dam/vauxhall/Home/PDFs/owners/owners-manuals/";
const FORD = "https://www.fordservicecontent.com/Ford_Content/";
const RENAULT = "https://www.user-manual.renault.com/";
const DACIA = "https://www.user-manual.dacia.com/en/";
const PEUGEOT = "https://public.servicebox.peugeot.com/APddb/modeles/";
const CITROEN = "https://service.citroen.com/ACddb/modeles/";
const MAZDA = "https://owners-manual.mazda.com/gen/en/";
const MAZDA_US = "https://www.mazdausa.com/";
const KIA = "https://ownersmanual.kia.com/full_webhelp/";
const MOPAR = "https://vehicleinfo.mopar.com/assets/publications/en-us/";
const HONDA_US = "https://techinfo.honda.com/rjanisis/pubs/QS/AH/";
const HONDA_PAGE = "/enu/GUID-4EA8356C-349E-45A2-962D-0C7FB879F222.html";
const HRV = ["https://owners.honda.com/utility/download?path=%2Fstatic%2Fpdfs%2F2021%2FHR-V%2F2021_HR-V_Maintenance_Minder_System.pdf"];

// Oil and inspection of one car and year, with and without a text menu.
const vwFour = (model: string, generation: string, years: readonly number[], sources: readonly string[], basic = true): Row[] =>
  [vwPremiumOil, vwPremiumInspection, ...(basic ? [vwBasicOil, vwBasicInspection] : [])].map((way) => [model, generation, years, way, sources]);

export const GUIDES: readonly MenuGuide[] = [
  ...cars("Volkswagen", "usa", [
    ["Golf", "V", [2008, 2009], vwClock, VW(10168280)],
    ["Jetta", "V", [2009], vwClock, VW(10168281)],
    ["Golf Variant", "VI", [2008, 2009], vwClock, VW(10168282)],
    ["Eos", "I", [2008, 2009], vwClock, VW(10168286)],

    ["Golf", "VI", [2010, 2011, 2012], vwText, VW(10168289)],
    ["Golf", "VI", [2013, 2014], vwText, VW(10168276)],
    ["Golf", "VI", [2011, 2012], vwBasic, VW(10168289)],
    ["Golf", "VI", [2013, 2014], vwBasic, VW(10168276)],
    ["Passat", "B6", [2009, 2010], vwText, VW(10168284)],
    ["Passat", "B6", [2010], vwBasic, VW(10168284)],
    ["Passat CC", "I", span(2009, 2012), vwText, VW(10168299)],
    ["Passat CC", "I", [2010, 2011], vwBasic, VW(10168299)],
    ["Tiguan", "I", [2010, 2011], vwText, VW(10168288)],
    ["Tiguan", "I", [2012, 2013], vwText, [...VW(10168275), ...nhtsa("2015/MC-10127713-9999")]],
    ["Tiguan", "I", [2011], vwBasic, VW(10168288)],
    ["Tiguan", "I", [2012, 2013], vwBasic, VW(10168275)],
    ["Golf Variant", "VI", span(2010, 2013), vwText, [...VW(10168290), ...nhtsa("2015/MC-10127714-9999")]],
    ["Golf Variant", "VI", span(2011, 2013), vwBasic, VW(10168290)],
    ["Jetta", "V", [2010], vwText, VW(10168293)],
    ["Jetta", "VI", [2012], vwText, VW(10168297)],
    ["Jetta", "VI", [2013], vwText, VW(10168277)],
    ["Jetta", "VI", [2011], vwBasic, VW(10168294)],
    ["Jetta", "VI", [2012], vwBasic, VW(10168297)],
    ["Jetta", "VI", [2013], vwBasic, VW(10168277)],
    ["Eos", "I", [2010, 2011], vwText, VW(10168286)],
    ["Beetle", "II", [2012], vwText, VW(10168296)],
    ["Beetle", "II", [2013], vwText, VW(10168279)],
    ["Beetle", "II", [2012], vwBasic, VW(10168296)],
    ["Beetle", "II", [2013], vwBasic, VW(10168279)],

    ...vwFour("Tiguan", "I", [2014], VW(10168275)),
    ...vwFour("Tiguan", "I", [2015], nhtsa("2015/MC-10121283-9999")),
    ...vwFour("Tiguan", "I", [2016], VW(10168306), false),
    ...vwFour("Golf Variant", "VI", [2014], VW(10168290)),
    ...vwFour("Beetle", "II", [2014], VW(10168279)),
    ...vwFour("Beetle", "II", [2016], VW(10168300)),
    ...vwFour("Beetle", "II", [2019], VW(10168317), false),
    ...vwFour("Jetta", "VI", [2014], VW(10168277)),
    ...vwFour("Jetta", "VI", [2016], VW(10168304)),
    ...vwFour("Passat NMS", "I", [2016], VW(10168305)),
    ...vwFour("Passat NMS", "I", [2019], VW(10168321)),
    ...vwFour("Passat CC", "I", [2016], VW(10168301), false),
    ...vwFour("Eos", "I", [2016], VW(10168302), false),
    ...vwFour("Atlas", "I", [2019], VW(10168316), false),

    ["Golf", "VII", [2016], vwQuestions, VW(10168303)],
    ["Golf", "VII", [2017], vwQuestions, nhtsa("2017/MC-10126859-9999")],
    ["Golf", "VII", [2019], vwQuestions, nhtsa("2019/MC-10165526-0001", "2018/MC-10150846-9999", "2019/MC-10168319-0001")],
    ["Golf", "VII", [2021], vwQuestions, nhtsa("2020/MC-10183300-0001")],
    ["Arteon", "I", [2019], vwQuestions, VW(10168315)],
    ["Tiguan", "II", [2019], vwQuestions, nhtsa("2018/MC-10150850-9999", "2019/MC-10168322-0001")],
    ["Tiguan", "II", [2020], vwQuestions, nhtsa("2020/MC-10171389-0001")],
    ["Jetta", "VII", [2019], vwQuestions, VW(10168320)],
    ["Tiguan", "I", [2017], vwHoldOn, VW(10167162)],
    ["Tiguan", "II", [2021], vwHoldOn, nhtsa("2021/MC-10198229-0001")],
    ["Atlas", "I", [2021], vwHoldOn, nhtsa("2020/MC-10183299-0001")],
    ["Atlas Cross Sport", "I", [2021], vwHoldOn, nhtsa("2020/MC-10183299-0001")],
    ["Tiguan", "II", [2019], vwDigital, nhtsa("2018/MC-10150850-9999", "2019/MC-10168322-0001")],
    ["Tiguan", "II", [2020], vwDigital, nhtsa("2020/MC-10171389-0001")],
    ["Jetta", "VII", [2019], vwDigital, VW(10168320)],
    ["Touareg", "II", [2011], touareg, VW(10168295)],
    ["Touareg", "II", [2012], touareg, nhtsa("2017/MC-10157363-9999", "2019/MC-10168298-0001")],
    ["Touareg", "II", [2013], touareg, VW(10168278)],
  ]),

  ...cars("Audi", "usa", [
    ["A4", "B8", [2010, 2011, 2012], audiMenu(AUDI_OLD), AUDI(10120880, 10120888, 10120896)],
    ["A4", "B8", [2013, 2015], audiMenu(AUDI_OLD, AUDI_CHECKS), AUDI(10120905, 10120922)],
    ["A5", "B8", [2010, 2011, 2012], audiMenu(AUDI_OLD), AUDI(10120881, 10120889, 10120897)],
    ["A5", "B8", [2013, 2014, 2015], audiMenu(AUDI_OLD, AUDI_CHECKS), AUDI(10120906, 10120914, 10120923)],
    ["Q5", "8R", [2010, 2011, 2012], audiMenu(AUDI_OLD), AUDI(10120884, 10120892, 10120901)],
    ["Q5", "8R", [2013, 2014], audiMenu(AUDI_OLD, AUDI_INTERVALS), AUDI(10120910, 10120918)],
    ["A6", "C6", [2010, 2011], audiMenu(AUDI_SYSTEMS), AUDI(10120882, 10120890)],
    ["A6", "C7", span(2012, 2015), audiMenu(AUDI_INTERVALS), AUDI(10120898, 10120907, 10120915, 10120924)],
    ["A7", "4G", span(2012, 2015), audiMenu(AUDI_INTERVALS), AUDI(10120899, 10120908, 10120916, 10120925)],
    ["A8", "D4", span(2011, 2014), audiMenu(AUDI_INTERVALS), AUDI(10120891, 10120900, 10120909, 10120917)],
    ["Q7", "4L", [2010, 2011], audiMenu(AUDI_SYSTEMS), AUDI(10120885, 10120893)],
    ["Q7", "4L", [2012, 2013, 2014], audiMenu(AUDI_SYSTEMS, AUDI_INTERVALS), AUDI(10120902, 10120911, 10120919)],
    ["A3", "8V", [2015, 2016], audiMenu(AUDI_8V), [...AUDI(10120921), ...nhtsa("2016/MC-10092830-0699")]],
    ["A3", "8P", [2011, 2012, 2013], audiKnob, AUDI(10120887, 10120895, 10120904)],
    ["TT", "8J", span(2010, 2014), audiKnob, AUDI(10120886, 10120894, 10120903, 10120912, 10120920)],
  ]),

  ...cars("SEAT", "europe", [
    ["Ibiza", "III", [2007], seatKnob, [`${SEAT}ibiza/my08_w22/en-uk/MI%20IBIZA%2002%2007_EN.pdf`]],
    ["Alhambra", "I", [2009], seatKnobHeld, [`${SEAT_UK}alhambra/my10_w22/en-uk/Alhambra_EN.pdf`]],
    ["Ibiza", "IV", [2011, 2014], seatSquares, [`${SEAT}ibiza/my12_w45/en-uk/Ibiza_EN.pdf`, `${SEAT_UK}ibiza/my15_w22/en-uk/Gama%20Ibiza_EN.pdf`]],
    ["Leon", "III", [2017], seatSame, [`${SEAT_UK}leon/my18_w45/en-uk/LEON_11_17_EN.pdf`]],
    ["Ibiza", "V", [2017, 2021], seatSame, [`${SEAT_UK}ibiza/my18_w45/en-uk/IBIZA_11_17_EN.pdf`, `${SEAT_UK}ibiza/my22_w48/en-uk/SEAT_IBIZA_11_21_EN.pdf`]],
    ["Ibiza", "V", [2021], seatDigital, [`${SEAT_UK}ibiza/my22_w48/en-uk/SEAT_IBIZA_11_21_EN.pdf`]],
    ["Ateca", "I", [2022], seatDigital, [`${SEAT}ateca/my23_w25/en-uk/ATECA_06_22_EN.pdf`]],
    ["Leon", "IV", [2021], seatLeon4, [`${SEAT}leon/my22_w25/en-uk/LEON_06_21_EN.pdf`]],
  ]),

  ...cars("Opel", "europe", [
    ["Astra", "J", [2012], opelLever, [`${VAUXHALL}astra/om_astra_kta-2685_6-vx-en_eu_my13_ed0812_18_en_vx_online.pdf`]],
    ["Insignia", "A", [2013], opelLever, [`${VAUXHALL}insignia/om_insignia_kta-2675_10-vx_eu_my13_ed0113_35_vx_en_online.pdf`]],
    ["Corsa", "E", [2016], opelLeverHeld, [`${VAUXHALL}corsa/ID-VCREORIE1608-en_21_online.pdf`]],
    ["Astra", "K", [2016, 2019], opelSettings, [`${VAUXHALL}astra/astra-owners-manual-february-2016.pdf`, `${VAUXHALL}astra/astra-owners-manual-january-2019.pdf`]],
    ["Astra", "K", [2016, 2019], opelWheel, [`${VAUXHALL}astra/astra-owners-manual-february-2016.pdf`, `${VAUXHALL}astra/astra-owners-manual-january-2019.pdf`]],
    ["Insignia", "B", [2018], opelBase, [`${VAUXHALL}insignia/Insignia-owners-manual-january-2018.pdf`]],
    ["Insignia", "B", [2018], opelWheel, [`${VAUXHALL}insignia/Insignia-owners-manual-january-2018.pdf`]],
    ["Astra", "L", [2026], opelL, [`${VAUXHALL}astra/New_Astra_owners_manual.pdf`]],
  ]),

  ...cars("Ford", "north-america", [
    ["Focus", "Mk3", [2013], fordPedals, [`${FORD}catalog/owner_guides/13focom2e.pdf`]],
    ["Fiesta", "Mk6", [2014], fordPedals, [`${FORD}catalog/owner_guides/14fstom1e.pdf`]],
    ["Fiesta", "Mk6", [2017], fordPedals, [`${FORD}Catalog/owner_information/2017-Ford-Fiesta-Owners-Manual-version-1_om_EN-US-EN-CA_10_2016.pdf`]],
    ["Fiesta", "Mk7", [2018], fordPedalsKey, [`${FORD}Catalog/owner_information/2018-Ford-Fiesta-Owners-Manual-version-1_om_EN-US_10_2017.pdf`]],
    ["Fusion", "II", [2013], fordPedals, ["http://www.fordservicecontent.com/ford_content/catalog/owner_guides/13fsnom3e.pdf"]],
    ["EcoSport", "B515", [2018], fordPedalsKey, [`${FORD}Catalog/owner_information/2018-Ford-EcoSport-Owners-Manual-version-1_om_EN_US.pdf`]],
    ["Mustang", "S197", [2012], fordSetup, [`${FORD}catalog/owner_guides/12musog3e.pdf`]],
  ]),

  ...cars("Renault", "europe", [
    ["Clio", "V", [2022], renaultOk, [`${RENAULT}sites/renault/files/CLIO-1292-9_ENG.pdf`]],
    ["Clio", "IV", span(2016, 2020), renaultKeys, [`${RENAULT}en/content/x98/section-1-getting-know-your-vehicle/trip-computer-trip-settings-15`]],
    ["Captur", "I", span(2013, 2017), renaultKeys, [`${RENAULT}en/section-1-getting-to-know-your-vehicle/trip-computer-trip-settings-0`]],
    ["Captur", "II", span(2019, 2024), renaultOk, [`${RENAULT}en/section-1-getting-to-know-your-vehicle/trip-computer-journey-parameters-0`, `${RENAULT}sites/renault/files/Captur-1317-9_ENG.pdf`]],
    ["Captur", "II", [2026], renaultOk, [`${RENAULT}en/content/renault-captur-1/getting-know-your-vehicle/trip-computer/journey-settings`]],
    ["Mégane", "IV", span(2015, 2019), renaultMegane, [`${RENAULT}en/content/bfb/section-1-getting-know-your-vehicle/board-computer-trip-settings-15`, `${RENAULT}sites/renault/files/Megane-1163-9_ENG.pdf`]],
    ["Mégane", "IV", span(2020, 2026), renaultOk, [`${RENAULT}en/section-1-getting-to-know-your-vehicle/trip-computer-and-warning-system-journey-parameters-2`]],
    ["Scénic", "III", [2015], renaultScenic, [`${RENAULT}sites/renault/files/Scenic_3_Ph2_-_1095-6_ENG.pdf`]],
    ["Kangoo", "III", [2025, 2026], renaultOk, [`${RENAULT}en/trip-computer/journey-settings-3`]],
  ]),

  ...cars("Dacia", "europe", [
    ["Duster", "III", [2024, 2025], renaultOk, [`${DACIA}content/duster/getting-know-your-vehicle/trip-computer/journey-settings`, `${RENAULT}en/trip-computer/journey-settings-5`]],
    ["Sandero", "III", [2024, 2025], renaultKeys, [`${DACIA}content/sandero-sandero-stepway/getting-know-your-vehicle/trip-computer/journey-settings`]],
    ["Spring", "I", [2025, 2026], daciaSpring, [`${DACIA}trip-computer/journey-parameters`]],
  ]),

  ...cars("Peugeot", "europe", [
    ["208", "I", [2018], psaTrip, [`${PEUGEOT}208/eGuide_208_208_ed01-18/pdfs/9999_9999_267_en-GB.pdf`]],
    ["208", "II", [2020], psaStart, [`${PEUGEOT}208.p2/eGuide_p21_ed01-20/pdfs/9999_9999_458_en-GB.pdf`]],
    ["2008", "II", [2020, 2023], psaStart, [`${PEUGEOT}2008.p2/eGuide_p24_ed01-20/pdfs/9999_9999_457_en-GB.pdf`, `${PEUGEOT}2008.p2/eGuide_p24_ed01-23_dag/pdfs/9999_9999_484_en-GB.pdf`]],
    ["308", "II", [2016], psaTrip, [`${PEUGEOT}308n/308n_308/ed01-16/en_us/308n_308n_308_ed01-16_en_us.pdf`]],
    ["308", "III", [2023], psaLight, [`${PEUGEOT}308.p5/eGuide_p512_ed01-23_dag/pdfs/9999_9999_482_en-GB.pdf`]],
    ["3008", "II", [2017], psaTrip, [`${PEUGEOT}3008/eGuide_3008_p84_ed01-17/pdfs/9999_9999_186_en-GB.pdf`]],
    ["3008", "II", [2022], psaWiper, [`${PEUGEOT}5008/eGuide_5008_5008n_ed01-22/pdfs/9999_9999_441_en-GB.pdf`]],
    ["5008", "II", [2022], psaWiper, [`${PEUGEOT}5008/eGuide_5008_5008n_ed01-22/pdfs/9999_9999_441_en-GB.pdf`]],
    ["3008", "III", [2024], psaLight, [`${PEUGEOT}3008.p6/eGuide_p64_ed01-24_dag/pdfs/9999_9999_527_en-GB.pdf`]],
    ["5008", "III", [2024], psaLight, [`${PEUGEOT}3008.p6/eGuide_p64_ed01-24_dag/pdfs/9999_9999_527_en-GB.pdf`]],
    ["Partner", "III", [2019], psaSpanner, [`${PEUGEOT}partner.k9/eGuide_k9vu_ed01-19/pdfs/9999_9999_295_en-GB.pdf`]],
  ]),

  ...cars("Citroën", "europe", [
    ["C3", "III", [2017, 2022], psaSpanner, [`${CITROEN}c3/eGuide_c3_c3n2_ed01-17_dag/pdfs/9999_9999_045_en-GB.pdf`, `${CITROEN}c3/eGuide_c3_c3n2_ed01-22/pdfs/9999_9999_451_en-GB.pdf`]],
    // Two manuals of the same year for two cars called C4, with another button.
    ["C4", "II", [2017], psaTrip, [`${CITROEN}c4/eGuide_c4_c4n_ed01-17_dag/pdfs/9999_9999_065_en-GB.pdf`]],
    ["C4", "II", [2017], psaLight, [`${CITROEN}c4c/eGuide_c4c_c4c_ed02-17_dag/pdfs/9999_9999_197_en-GB.pdf`]],
    ["C4", "III", [2020], psaLight, [`${CITROEN}c4.c41/eGuide_c41_ed01-20/pdfs/9999_9999_371_en-GB.pdf`]],
    ["Berlingo", "II", [2017], psaTrip, [`${CITROEN}berlingo/eGuide_berlingo_berlingo2tp_ed01-17/pdfs/9999_9999_185_en-GB.pdf`]],
    ["Berlingo", "III", [2019], psaSpanner, [`${CITROEN}berlingo.k9/eGuide_k9vp_ed01-19_dag/pdfs/9999_9999_292_en-GB.pdf`]],
    ["C3 Aircross", "I", [2021], psaService, [`${CITROEN}c3aircross/eGuide_a88_ed01-21_dag/pdfs/9999_9999_435_en-GB.pdf`]],
    ["C5 Aircross", "I", [2018], psaService, [`${CITROEN}c5ac.c8/eGuide_c84_ed01-18_dag/pdfs/9999_9999_263_en-GB.pdf`]],
  ]),
  ...cars("DS", "europe", [
    ["DS 4", "II", [2021], psaStart, ["https://service.citroen.com/DSddb/modeles/ds4.d4/eGuide_d41_ed01-21/pdfs/9999_9999_405_en-GB.pdf"]],
  ]),

  ...cars("Nissan", "europe", [
    ["Qashqai", "J12", [2022], { ...nissan("Service"), look: "e-Power" }, ["https://libs-europe.nissan-cdn.net/nissan-prod-iom/ie/en/qashqai-epower-om_hj12_en2_2022-present/pdf/qashqai-epower-om_hj12_en2_november-2022.pdf"]],
  ]),
  ...cars("Nissan", "usa", [
    ["Rogue", "T33", [2022], nissan("Oil Control System"), ["https://www.nissanusa.com/content/dam/Nissan/us/manuals-and-guides/rogue/2022/2022-nissan-rogue-owner-manual.pdf"]],
    ["Altima", "L34", [2020], nissan("Oil Control System"), ["https://owners.nissanusa.com/content/techpub/ManualsAndGuides/Altima/2020/2020-Altima-owner-manual.pdf"]],
  ]),

  // The web manuals of Mazda name no year.
  ...cars("Mazda", "world", [
    ["3", "BM", [], mazda("@selector", ["flexible", "workshop"]), [`${MAZDA}mazda3/mazda3_8gd7ee17h/contents/07030404.html`, `${MAZDA}mazda3/mazda3_8gd7ee17h/contents/07020401.html`]],
    ["2", "DJ", [], mazda("@selector", ["flexible"]), [`${MAZDA}mazda2/mazda2_8gl7ee18c/contents/07020401.html`]],
    ["6", "GJ", [], mazda("@dimmer", ["flexible", "workshop"]), [`${MAZDA}mazda6/mazda6_8hh3ee19c/contents/07030404.html`, `${MAZDA}mazda6/mazda6_8gk3ee18c/contents/07020401.html`]],
    ["MX-5", "ND", [], mazda("@selector", ["flexible", "workshop"]), [`${MAZDA}mx-5/mx-5_8ja8ee19k/contents/07030404.html`]],
  ]),
  ...cars("Mazda", "usa", [
    ["CX-5", "KF", [2018], mazda("@dimmer", []), [`${MAZDA_US}static/manuals/2018/cx5/contents/07020401.html`]],
    ["CX-3", "DK", [2018], mazda("@selector", ["flexible", "workshop"]), [`${MAZDA_US}static/manuals/2018/cx3/contents/07030404.html`]],
    ["3", "BM", [2014], mazda("TRIP", []), [`${MAZDA_US}siteassets/pdf/owners-optimized/2014/mazda3-5door/2014-mazda3-maintenance-schedule.pdf`]],
  ]),
  ...cars("Mazda", "north-america", [
    ["6", "GJ", [2020], mazdaScreen("Oil Change", "oil"), [`${MAZDA_US}static/manuals/2020/mazda6/contents/07020402.html`]],
    ["6", "GJ", [2020], mazdaScreen("Scheduled", "inspection"), [`${MAZDA_US}static/manuals/2020/mazda6/contents/07020402.html`]],
  ]),

  ...cars("Hyundai", "europe", [
    ["Kona", "OS", [2019], koreaTwice, ["https://www.hyundai.com/content/dam/hyundai/bh/en/data/marketing/manual/kona/2019/Kona-OS-Euro-2019.pdf"]],
  ]),
  ...cars("Kia", "europe", [
    ["Soul", "PS", [2019], koreaTwice, [`${KIA}PS/2019/en_GB/manual/20180723074429689_3TM87J5L.pdf`]],
    ["Stonic", "YB", [2023], koreaTwice, [`${KIA}YBC/2023/en_RG/topics/chapter4_14_1.html`]],
    ["Sportage", "NQ5", [2022], kiaMenu("Settings > Cluster > Service Interval > Reset"), [`${KIA}NQ5S/2022/en_RG/topics/chapter4_14_1.html`]],
  ]),
  ...cars("Kia", "usa", [
    ["Sportage", "NQ5", [2025], kiaMenu("Vehicle settings > Service Interval > Reset"), [`${KIA}NQ5/2025/en_US/topics/chapter4_17_4.html`]],
  ]),

  ...cars("Honda", "usa", [
    ["HR-V", "II", [2021], hondaKnob, HRV],
    ["HR-V", "II", [2021], hondaMenu, HRV],
    // Sold as Fit in the USA.
    ["Jazz", "GK", [2019], hondaKnob, [`${HONDA_US}A1919T5AWG${HONDA_PAGE}`]],
    ["Jazz", "GK", [2019], hondaMenu, [`${HONDA_US}A1919T5AWG${HONDA_PAGE}`]],
    ["Civic", "X", [2019], civicWheel, [`${HONDA_US}ATBA1919WG${HONDA_PAGE}`]],
    ["Civic", "X", [2019], civicScreen, [`${HONDA_US}ATBA1919WG${HONDA_PAGE}`]],
  ]),
  ...cars("Mitsubishi", "canada", [
    ["Outlander", "GN", [2023], nissan("Oil Control System"), ["https://www.mitsubishi-motors.ca/content/dam/mitsubishi-motors-ca/en/manuals/outlander/23_Outlander_English.pdf"]],
  ]),

  ...cars("Alfa Romeo", "north-america", [
    ["Giulia", "952", span(2018, 2023), fcaPedal(5, "2.0 Turbo, 280 hp"), nhtsa("2022/MC-10226029-9999")],
    ["Stelvio", "949", span(2018, 2023), fcaPedal(5, "2.0 Turbo, 280 hp"), nhtsa("2022/MC-10226029-9999")],
    ["Tonale", "I", [2023, 2024], fcaPedal(3), nhtsa("2024/MC-11008914-0001")],
  ]),
  ...cars("Dodge", "north-america", [["Hornet", "I", [2023, 2024], fcaPedal(3), nhtsa("2024/MC-11008914-0001")]]),
  ...cars("Jeep", "usa", [
    ["Wrangler", "JL", [2021, 2024], jeepDisplay, [`${MOPAR}Jeep/2021/Wrangler/5690670_21_JL_OM_EN_USC_DIGITAL_E5.pdf`, `${MOPAR}Jeep/2024/Wrangler/5538906_24_JL_OM_EN_USC_DIGITAL_E2.pdf`]],
  ]),
  ...cars("Ram", "usa", [
    ["1500", "V", [2024], jeepDisplay, [`${MOPAR}Ram/2024/1500_DT/5538888_24_DT_OM_EN_USC_DIGITAL_E1.pdf`]],
    ["1500", "V", [2025], fcaPedal(3), [`${MOPAR}Ram/2025/1500_DT/103216_25_DT_OH_EN_USC_DIGITAL_E5.pdf`]],
  ]),
  ...cars("Chevrolet", "usa", [
    ["Silverado", "K2XX", [2018], gmPedal, ["https://www.chevrolet.com/ownercenter/content/dam/gmownercenter/gmna/dynamic/manuals/2018/Chevrolet/Silverado/2018-chevrolet-silverado-owners-manual.pdf"]],
    ["Colorado", "II", [2017], gmPedal, ["https://www.chevrolet.com/ownercenter/content/dam/gmownercenter/gmna/dynamic/manuals/2017/Chevrolet/Colorado/Owner's%20Manual.pdf"]],
    ["Tahoe", "GMT900", [2010], gmPedalFirst, ["https://contentdelivery.ext.gm.com/content/dam/cope/en_us/public/pdf_assets/active/owners_manuals_browse/2010/2k10tahsub-630068020051554127.pdf"]],
    ["Suburban", "GMT900", [2010], gmPedalFirst, ["https://contentdelivery.ext.gm.com/content/dam/cope/en_us/public/pdf_assets/active/owners_manuals_browse/2010/2k10tahsub-630068020051554127.pdf"]],
  ]),
];

// --- Only the workshop, says the maker ------------------------------------------------

const ELUM = "https://aftersales.fiat.com/eLumData/EN/";
const MERCEDES = "https://static.oneweb.mercedes-benz.com/css-oom-assets/";
const MG = "https://cdn.mgmotor.eu/manuals/";
const only = (brand: string, model: string, generation: string, years: readonly number[], ...sources: string[]): WorkshopOnly => ({
  brand,
  model,
  generation,
  years,
  sources,
});

export const WORKSHOP_ONLY: readonly WorkshopOnly[] = [
  only("Volkswagen", "Passat", "B6", [2008], ...VW(10168284)),
  only("Volkswagen", "Tiguan", "I", [2009], ...VW(10168288)),
  { ...only("SEAT", "Toledo", "IV", [2014], `${SEAT_UK}toledo/my15_w45/en-uk/Toledo_EN.pdf`), advisedAgainst: true },
  only("Mercedes-Benz", "C-Klasse", "W204", [2012], `${MERCEDES}en-ca/pdf/mercedes-c-class-sedan-2012-w204-operators-manual-1.pdf`),
  only("Mercedes-Benz", "A-Klasse", "W169", [2008], `${MERCEDES}en-du/pdf/mercedes-a-class-hatchback-2008-w169-owners-manual-01.pdf`),
  only("Mercedes-Benz", "B-Klasse", "W245", [2008], `${MERCEDES}en-do/pdf/mercedes-b-class-sports-tourer-2008-w245-owners-manual-1.pdf`),
  only("Smart", "Fortwo", "453", [2016], "https://www.mbusa.com/content/dam/mb-nafta/us/smart/manuals/2016/owners_manual.pdf"),
  only("Fiat", "500", "I", [2010, 2018], `${ELUM}00/150_500/00_150_500_603.81.684_EN_01_02.10_L_LG/00_150_500_603.81.684_EN_01_02.10_L_LG.pdf`, `${ELUM}00/150_500/00_150_500_603.91.750_EN_01_09.18_L_LG/00_150_500_603.91.750_EN_01_09.18_L_LG.pdf`),
  only("Fiat", "Panda", "II", [2011], `${ELUM}00/169_PANDA/00_169_PANDA_603.81.697_EN_03_09.11_L_LG/00_169_PANDA_603.81.697_EN_03_09.11_L_LG.pdf`),
  only("Fiat", "Panda", "III", [2012], `${ELUM}00/319_PANDA/00_319_PANDA_603.99.249_EN_01_09.12_L_LG/00_319_PANDA_603.99.249_EN_01_09.12_L_LG.pdf`),
  only("Fiat", "Punto", "II", [2007], `${ELUM}00/188_PUNTOCLASSIC/00_188_PUNTOCLASSIC_603.45.868_EN_02_03.07_L_LG/00_188_PUNTOCLASSIC_603.45.868_EN_02_03.07_L_LG.pdf`),
  only("Fiat", "Grande Punto", "III", [2010, 2014], `${ELUM}00/199_GRANDEPUNTOACTUAL/00_199_GRANDEPUNTOACTUAL_603.81.637_EN_02_04.10_L_LG/00_199_GRANDEPUNTOACTUAL_603.81.637_EN_02_04.10_L_LG.pdf`, `${ELUM}00/199_PUNTO2012/00_199_PUNTO2012_603.99.502_EN_01_06.14_L_EL/00_199_PUNTO2012_603.99.502_EN_01_06.14_L_EL.pdf`),
  only("Fiat", "Tipo", "II", [2017], `${ELUM}00/357_TIPO5P/00_357_TIPO5P_603.91.284_EN_01_01.17_L_LG/00_357_TIPO5P_603.91.284_EN_01_01.17_L_LG.pdf`),
  only("Alfa Romeo", "Giulietta", "940", [2015], `${ELUM}83/191_GIULIETTA/83_191_GIULIETTA_604.38.735_EN_04_09.15_L_LG/83_191_GIULIETTA_604.38.735_EN_04_09.15_L_LG.pdf`),
  only("Alfa Romeo", "MiTo", "I", [2008], `${ELUM}83/145_MiTo/83_145_MiTo_604.38.043_EN_01_10.08_L_LG/83_145_MiTo_604.38.043_EN_01_10.08_L_LG.pdf`),
  only("Alfa Romeo", "159", "I", [2007], `${ELUM}83/140_ALFA159/83_140_ALFA159_604.31.670_EN_01_01.07_L_LG/83_140_ALFA159_604.31.670_EN_01_01.07_L_LG.pdf`),
  only("Alfa Romeo", "Tonale", "I", [2022], `${ELUM}83/965_TONALE/83_965_TONALE_603.93.733_EN_01_03.22_L_LG/83_965_TONALE_603.93.733_EN_01_03.22_L_LG.pdf`),
  only("Citroën", "Jumper", "II", [2012], `${CITROEN}jumper/jumper_jumper/ed02-12/en_us/jumper_jumper_jumper_ed02-12_en_us.pdf`),
  only("MG", "ZS", "II", [2023], `${MG}ZS-HEV-owners-manual-EN.pdf`, `${MG}1.-ZS-EV_Owners-Manual.pdf`),
  only("MG", "HS", "I", [2023], `${MG}MG-HS-service-manual-01-2023.pdf`),
  only("MG", "MG5", "I", [2021], `${MG}2.-MG5_Service-Manual_ENG-20210514.pdf`),
];
