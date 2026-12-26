/**
 * What to search on Pinterest for each theme of docs/THEMES.md, in the words people use there.
 * One line for each theme: its name | the short name for general searches | searches for its look.
 */
const TABLE = `
# Glass and light
Glassmorphism|glassmorphism|glassmorphism ui cards;frosted glass graphic design
Liquid glass|liquid glass|liquid glass ui design;glass refraction 3d render
Spatial / VisionOS|spatial ui|vision pro interface design;floating glass panels ui
Dimensional layering|layered ui|layered cards ui depth;overlapping shapes graphic design
Frutiger Aero|frutiger aero|frutiger aero aesthetic;glossy glass water sky 2000s design
Four Colors|2000s tech design|frutiger aero four colors;lime blue pink orange 2000s tech graphic
# Soft 3D and real materials
Neumorphism|neumorphism|neumorphism ui design;soft ui buttons dashboard
Soft UI Evolution|soft ui|modern soft ui app design;soft shadow cards interface
Claymorphism|claymorphism|claymorphism 3d icons;clay 3d illustration cute
Skeuomorphism|skeuomorphism|skeuomorphic ui knobs;realistic icon design leather wood
3D and hyperrealism|hyperrealistic 3d|hyperrealistic 3d render product;octane render still life
3D product preview|3d product render|product 3d render studio light;product visualization podium
Tactile / squishy|squishy 3d|inflated 3d type;squishy soft 3d objects
Blob World|3d blob|weird 3d blob character;abstract blob render colorful
Metal and chrome|chrome design|liquid chrome graphic design;chrome type 3d poster
Low poly 3D|low poly|low poly landscape illustration;low poly 3d art
Stop-motion CGI|clay animation 3d|clay puppet 3d character;stop motion style blender render
# Minimal and clean
Minimalism|minimalist design|minimalist poster white space;minimal layout graphic design
Bold minimalism|bold minimalism|huge typography minimal poster;oversized type black and white layout
Neo-minimalism|neo minimalism|modern minimal layout one detail;micro maximalism graphic design
Resonant Stark|stark minimal design|stark emotional minimal poster;quiet minimal photography layout
Snug Simple|warm minimalism|cozy minimal branding;warm neutral simple illustration
Flat design|flat design|flat design illustration;flat vector icons shapes
Vector Minimalism|minimal vector|2010s flat vector tech illustration;minimal vector landscape
Material design|material design|material design ui cards;google material layers paper
Dark mode|dark mode ui|dark mode ui design accent color;black app interface
E-ink / paper|e-ink design|e ink display interface;black ink on paper minimal layout
Mono luxury|luxury branding|black and ivory luxury branding;quiet luxury graphic design
Austurbane|elegant serif branding|black beige gold serif branding;elegant white space editorial
Japandi|japandi|japandi graphic design;japanese scandinavian minimal poster
Eco-Beige|1990s natural design|1990s eco packaging kraft paper;natural beige 90s catalog design
AI-native|ai app ui|ai chat interface design;ai assistant app ui
# Grid and editorial
Bento grid|bento grid|bento grid ui design;bento box layout presentation
Swiss / International|swiss design|swiss style poster;international typographic style grid
Swiss Modernism 2.0|modern swiss design|modern swiss poster typography;grid system poster contemporary
Editorial / magazine|editorial design|magazine layout design;editorial typography spread
Utilitarian|utilitarian design|wayfinding signage design;utilitarian label graphic design
Micro-Industrial|industrial label design|technical label graphic design;industrial packaging small type codes
Blueprint|blueprint design|blueprint technical drawing poster;exploded view diagram product
Data dashboard|data visualization|data dashboard ui design;infographic data visualization poster
Broadcast news|broadcast graphics|news lower third design;broadcast graphics package tv
Utopian Scholastic|utopian scholastic|utopian scholastic aesthetic;1990s encyclopedia dorling kindersley page
Paperback Chic|vintage paperback|retro serif book cover;1970s paperback cover design
# Gradient, colour and blur
Aurora|aurora gradient|aurora gradient background;northern lights gradient poster
Gradient mesh|mesh gradient|mesh gradient poster;colorful gradient mesh background
Holographic|holographic|holographic foil design;iridescent texture graphic design
Grainy blur|grainy gradient|grainy gradient poster;blurry aura gradient art
Hyper-Bloom|dreamy glow|dreamy bloom glow flowers 3d;soft glowing surreal landscape
Vibrant block colour|color block design|color blocking graphic design;bold color block poster
Dopamine design|dopamine design|dopamine color graphic design;bright saturated playful branding
Polychrome|rainbow gradient|polychrome iridescent rainbow art;multicolor spectrum poster
# Bold and brutal
Brutalism|brutalist design|brutalist graphic design poster;brutalist web design
Neubrutalism|neubrutalism|neubrutalism ui design;neo brutalism thick border hard shadow
Nu-Brutalism|new brutalism poster|heavy type clashing colors poster;brutalist swiss typography
Sportsbrut|sports graphic design|sports poster bold typography;athletic brand grid layout
Anti-design|anti design|anti design poster;chaotic experimental graphic design
Maximalism|maximalist design|maximalist graphic design;maximalism pattern collage poster
Gen Z chaos|gen z design|gen z graphic design collage;chaotic sticker meme layout
Hyper-Individualism|weird graphic design|strange personal graphic design;eclectic handmade poster
Surreal and absurd|surreal collage|absurd surreal photo collage;giant object surreal advertising
# Playful and cute
Naive design|naive illustration|naive art illustration;childlike wobbly drawing poster
Digi-Cute|pixel cute|cute pixel art icons;kawaii retro computer pastel
Cute-alism|cute brutalism|cute brutalist web design;playful character brutalist layout
Kidcore|kidcore|kidcore aesthetic;primary color toys crayons collage
Preschool Pop|1990s kids design|crayon alphabet blocks graphic;preschool 90s poster design
Corporate Memphis|flat people illustration|corporate memphis illustration;flat character long limbs vector
Quirky illustration|quirky illustration|quirky character illustration;odd proportions editorial illustration
Mascot-led|mascot design|brand mascot character design;retro mascot logo
Gamified|gamification ui|gamified app ui badges;reward level up screen design
Kawaii|kawaii|kawaii illustration pastel;kawaii sticker design
Superflat Pop|superflat|superflat art flowers;japanese pop art glossy characters
Curly Girly|curly lettering|curly whimsical lettering;swirly girly 2000s design
Wacky Pomo|1990s kids aesthetic|wacky 90s cartoon graphic design;zany 90s shapes squiggles
Memphis Jr.|memphis kids design|memphis pattern for kids;80s 90s kids geometric shapes
Neon Ooze|slime design|90s slime graphic design;neon green ooze toxic art
Isometric|isometric illustration|isometric room 3d;isometric city illustration
Trinket|trinket collection|small objects flat lay collection;trinket illustration grid
# Futuristic and tech
Cyberpunk|cyberpunk|cyberpunk graphic design poster;cyberpunk neon city night
HUD / sci-fi|hud design|sci fi hud interface;futuristic ui fui screen
Surveillance|surveillance aesthetic|cctv camera overlay graphic;face tracking box poster
Terminal / code|terminal aesthetic|green terminal screen design;code typography poster
Cybernetic|cybernetic art|cybernetic futuristic graphic;techno poster machine
Retro-futurism|retro futurism|retro futurism poster;retro future city illustration
Cassette Futurism|cassette futurism|cassette futurism interface;1970s sci fi control panel
Hexatron|hexagon sci fi|hexagon grid sci fi interface;angular 2010s sci fi ui
Cyberbougie|tech startup branding|late 2010s tech branding gradient;sleek crypto fintech design
Corporate Cyberspace|1990s cyberspace|90s cyberspace graphic design;1990s computer magazine cover
Early Cyber|early cyber design|1990s rave flyer digital;early computer graphics distorted type
Silicon Dreams|1980s computer graphics|80s cgi surreal render;early 90s 3d raytrace art
Space / galactic|space design|space poster design planets;galaxy retro space illustration
Neo-Vectorheart|gamer graphic design|esports graphic design angles;modern vector tech shapes
# Handmade and collage
Collage|collage design|paper collage poster;type collage cut out letters
Mixed media|mixed media design|mixed media graphic design;photo with drawing overlay poster
Tactile Craft|embroidery design|embroidered graphic design;stitched fabric texture type
Paper cut|paper cut art|layered paper cut illustration;paper craft set design
Hand-drawn|hand drawn design|hand drawn doodle on photo;scribble arrows annotation design
Anti-polish / raw|scanned texture design|raw scanned graphic design;imperfect photocopy layout
Organic and imperfect|letterpress design|letterpress texture poster;imperfect ink print type
Watercolour|watercolor design|watercolor wash background;watercolor illustration soft edges
Chalkboard|chalkboard design|chalkboard lettering;chalk drawing blackboard illustration
Risograph|risograph|risograph print poster;riso two color illustration
Stop motion|stop motion|stop motion paper animation;stop motion set design objects
Candid Camera Roll|candid photo aesthetic|photo dump layout;unposed flash phone photography
Sticker|sticker design|sticker collage graphic design;cut out sticker white border
Indiecraft|indie craft design|2000s indie handmade illustration;hipster hand lettering poster
Hipness Purgatory|hipster illustration|ironic hipster drawing 2000s;loose line indie poster
Whimsicraft|whimsical folk craft|whimsical folk collage;90s craft suns stars illustration
Mission School|mission school art|mission school san francisco art;weathered muted collage folk art
Live Laugh Love|rustic sign design|rustic wood sign brush script;farmhouse typography quote
Dollar Store Vernacular|homemade flyer design|cheap store flyer typography;vernacular price sign design
# Grunge, punk and distortion
Punk grunge / zine|punk zine|punk zine layout;photocopy grunge poster
Glitch|glitch art|glitch art poster;glitch effect typography
RGB split|rgb split|rgb split portrait;chromatic aberration poster
Distorted portrait|distorted portrait|warped scan portrait;stretched face photo art
Distorted Cut|sliced portrait|sliced photo collage portrait;glitch strip cut photo
Acidgrafix|acid graphics|acid graphic design poster;chrome acid type
Corporate Grunge|1990s grunge design|90s grunge typography magazine;david carson style layout
Corporate Scene|2000s pop punk design|2000s emo scene graphic;pop punk poster grunge vector
Urban Grunge|urban grunge|2000s urban vector grunge silhouette;street style splatter graphic
Graffiti Pop|graffiti pop art|1980s graffiti pop art;keith haring style street art
Jumbled Font|ransom note type|mixed font typography poster;ransom note lettering
Pacific Punk Wave|new wave design|1980s california new wave graphic;april greiman poster
Rad Dog / Neon Surf|80s surf design|80s neon surf graphics;skate paint splash 80s
Indie Sleaze|indie sleaze|indie sleaze flash photography;2000s party flyer
Electroclash|electroclash|electroclash poster 2000s;neon glam clash graphic
# Internet nostalgia
Y2K|y2k design|y2k graphic design poster;y2k chrome bubble interface
Neo-Y2K|neo y2k|neo y2k graphic design;modern y2k chrome star poster
Dial-Up Delight|old web aesthetic|90s website design geocities;old internet web collage
Signal graphics|90s techno graphics|90s techno flyer graphic;designers republic poster
Pixel art|pixel art|pixel art scene;8 bit game interface
Pixelscape|isometric pixel art|isometric pixel city;eboy pixel art
Retro video game|low poly game|ps1 graphics aesthetic;n64 style render
Metalheart|metalheart design|metalheart graphic design;2000s abstract 3d metal render
Vectorheart|vectorheart|vectorheart design;2000s vector tech poster
McBling|mcbling|mcbling aesthetic;2000s pink glitter rhinestone design
Bubblegum Bling|glossy pink 3d|bubblegum pink glossy 3d type;modern mcbling chrome pink
Gen X Soft Club|gen x soft club|gen x soft club aesthetic;90s blue blurry city night
Gen-X Home|1990s home design|late 90s home catalog blurry pastel;90s soft minimal lifestyle ad
Millennium Disco|2000s disco design|2000 disco futuristic poster;nu disco graphic design
Ultramodern Revival|space age revival|y2k space age interior;60s 70s ultramodern plastic design
Internet Awesomesauce|2010s internet humor design|2010 epic meme poster art;cat space laser poster
# 1970s, 1980s and film retro
Vintage film|vintage film look|film grain light leak photo;faded 35mm film still
VHS / analogue|vhs aesthetic|vhs overlay screen;analog tv static graphic
Vaporwave|vaporwave|vaporwave poster statue;vaporwave retro computer pink
Synthwave / Outrun|synthwave|synthwave sunset grid;outrun 80s chrome logo
Laser Grid|laser grid 80s|80s laser grid background;tron neon grid
Memphis|memphis design|memphis design pattern;80s memphis group poster
Airbrush Surrealism|80s airbrush art|80s airbrush chrome illustration;surreal airbrush poster
Supergraphic Ultramodern|supergraphics|70s supergraphics wall stripes;70s stripes curves poster
Radical Surrealism|1970s pop surrealism|70s surreal pop art illustration;italian radical design objects
Deco-Luxe|80s art deco|80s art deco revival poster;luxury 80s airbrush deco
Disco Deco|disco art deco|1970s disco art deco poster;deco lettering disco album cover
Factory Pomo|factory pomo|factory pomo design;90s gears bauhaus illustration
Contempo Eclectic|80s eclectic pattern|80s postmodern pattern shapes;contempo 80s textile design
New Wave Tropical|80s tropical design|80s tropical new wave poster;miami palm flamingo 80s graphic
Pastel Southwestern|80s southwestern design|pastel desert 80s poster;southwest cactus pastel art
Corporate Hippie|1970s flower design|70s hippie advertising design;70s rainbow flower poster
Diner Kitsch|1950s diner design|50s diner menu design;retro diner neon sign
Googie Kitsch|googie design|googie architecture sign;atomic age starburst illustration
Frasurbane|1990s elegant design|frasurbane aesthetic;90s serif warm sepia design
Neoclassical Pomo|postmodern classical|postmodern column graphic design;80s roman column poster
Pomo Faux Ruins|faux ruins 90s|postmodern faux ruins interior;90s broken column crumbling set
Festival Marketplace|1980s marketplace design|festival marketplace 80s signage;colorful banner market graphics
Themed Spaces|90s themed interior|90s themed restaurant interior;theme park environment design
# Art history classics
Victorian|victorian design|victorian typography poster;ornate victorian label border
Gay Nineties Revival|1890s style lettering|1970s victorian revival lettering;old time saloon poster type
Arts and Crafts|arts and crafts movement|william morris pattern;arts and crafts book cover
Art Nouveau|art nouveau|art nouveau poster mucha;art nouveau frame border
Art Deco|art deco|art deco poster gold;art deco geometric pattern frame
Decoplex|1990s art deco|90s movie theater art deco design;hollywood deco 90s graphic
Bauhaus|bauhaus|bauhaus poster geometric;bauhaus shapes composition
Constructivism|constructivism|russian constructivism poster;red black diagonal poster
De Stijl|de stijl|de stijl composition poster;mondrian graphic design
Dada|dada collage|dada typography poster;dada photomontage
Cubism|cubism|cubist illustration poster;cubism portrait design
Futurism|italian futurism|italian futurism poster speed;futurist typography
Surrealism|surrealism|surrealist collage art;dreamlike surreal scene photography
Mid-century modern|mid century modern|mid century modern poster;1950s atomic illustration
Pop art|pop art|pop art comic halftone;pop art poster portrait
Op art|op art|op art black and white pattern;optical illusion poster
Psychedelic|psychedelic design|60s psychedelic poster;psychedelic lettering wavy
Groovival|groovy 90s design|90s flower power daisy;groovy retro flower smiley
Postmodern|postmodern design|postmodern graphic design poster;wolfgang weingart poster
Genericana|vintage american sign|vintage americana label;hand painted sign lettering
Industrial Americana|1940s clip art design|1940s industrial advertising illustration;retro clip art muted poster
Soft Colonial Wanderlust|vintage travel design|vintage travel map collage;old explorer journal layout
# Nature and culture
Organic / biophilic|organic design|organic shapes botanical poster;biophilic branding
Biomimetic|biomimicry design|generative growth pattern art;cell structure organic 3d
Nature Distilled|earth tone design|earth tone natural branding;clay sand stone palette
Elemental Folk|folk art design|modern folk art illustration;folk pattern symbols poster
Local and cultural|indian folk art design|madhubani modern graphic design;traditional pattern contemporary poster
Ukiyo-e|ukiyo-e|ukiyo e wave print;japanese woodblock modern illustration
Boho-Chic|boho design|boho abstract poster;bohemian terracotta arch print
Nouveau Organic|1990s organic design|90s organic flowing shapes graphic;natural swirl 90s packaging
Global Village Coffeehouse|global village coffeehouse|global village coffeehouse aesthetic;90s sun swirl woodcut illustration
Zen-X|90s zen design|90s zen spa packaging;stones bamboo 90s minimal graphic
# Dark, gothic and fantasy
Neon-Noir|neon noir|neon noir film still;red neon night portrait
Cinematic|cinematic title design|movie title sequence design;cinematic wide shot lighting
Future Medieval|future medieval|modern blackletter poster chrome;medieval futurism graphic
Whimsigothic|whimsigothic|whimsigothic aesthetic;celestial moon star 90s illustration
Industrial Gothic|industrial gothic|90s industrial music graphic;rust wire dark collage
Cyberdelia|cyberdelia|cyberdelic 90s rave art;psychedelic computer art 90s
Analogue horror|analog horror|analog horror tv screen;creepy vhs broadcast
Pulp Fantasy|1970s sci fi art|70s sci fi book cover painting;pulp fantasy landscape
Renaissance Revival|renaissance collage|renaissance painting modern collage;90s renaissance angel design
Mid-Century Medieval|mid century fairy tale|1950s medieval illustration castle;eyvind earle castle
# Type and motion led
Kinetic typography|kinetic typography|kinetic typography poster;repeating type motion poster
Liquid / experimental type|experimental typography|liquid type distortion poster;melting letters design
Ink trap type|ink trap font|ink trap typeface specimen;ink trap type poster
Motion-led branding|motion branding|dynamic logo identity system;motion identity storyboard
Parallax storytelling|parallax illustration|layered landscape illustration depth;scroll storytelling web design
Micro-interactions|micro interaction ui|button animation ui states;toggle interaction design
Mixed 2D and 3D|2d and 3d mixed|2d drawing on 3d render;flat illustration with 3d objects
Photos in shapes|photo shape mask|photo in shape layout design;image mask geometric collage
Quiet restraint|quiet minimal film|calm still frame minimal title;slow cinema composition negative space
`;

export interface ThemeIdeas {
  name: string;
  group: string;
  /** Searches for pins: the look first, then how it moves, its letters and its colours. */
  searches: string[];
  /** The search for boards. */
  boards: string;
}

export const THEME_IDEAS: ThemeIdeas[] = [];
let group = "";
for (const line of TABLE.trim().split("\n")) {
  if (line.startsWith("# ")) {
    group = line.slice(2);
    continue;
  }
  const [name, short, looks] = line.split("|");
  THEME_IDEAS.push({ name, group, searches: [...looks.split(";"), `${short} motion graphics`, `${short} typography`, `${short} color palette`], boards: short });
}
