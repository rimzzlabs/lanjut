// biome-ignore format: a word list reads better in rows
/**
 * Words a posting uses that say nothing about the job: grammar words in the
 * app languages that put a space between words, and the filler every posting
 * repeats. A posting's language is not known, so one list covers them all.
 * Chinese puts no space between words, so it has no entry here. Written without
 * accents, because the match compares text with its accents removed.
 */
export const MATCH_STOP_WORDS: ReadonlySet<string> = new Set([
  // English
  "a", "about", "above", "across", "after", "all", "also", "an", "and", "any",
  "are", "as", "at", "be", "been", "being", "both", "but", "by", "can", "do",
  "does", "each", "either", "etc", "for", "from", "get", "has", "have", "how",
  "if", "in", "into", "is", "it", "its", "just", "least", "like", "more",
  "most", "must", "nice", "no", "not", "of", "on", "one", "or", "other", "our",
  "out", "over", "own", "per", "plus", "should", "so", "some", "such", "than",
  "that", "the", "their", "them", "then", "there", "these", "they", "this",
  "those", "through", "to", "under", "up", "us", "use", "using", "very", "via",
  "want", "we", "well", "what", "when", "where", "which", "while", "who",
  "whom", "why", "will", "with", "within", "would", "you", "your",
  // English posting filler
  "ability", "able", "apply", "candidate", "company", "day", "environment",
  "excellent", "experience", "good", "great", "help", "ideal", "job", "join",
  "looking", "new", "opportunity", "position", "preferred", "required",
  "requirement", "responsibility", "responsible", "role", "skill", "strong",
  "team", "work", "working", "year", "bonus", "closely", "familiar",
  "knowledge", "player", "proven", "solid", "understanding", "daily",
  "need", "seeking",
  // Indonesian
  "ada", "adalah", "agar", "akan", "atau", "bagi", "bahwa", "dalam", "dan",
  "dapat", "dari", "dengan", "di", "harus", "ini", "itu", "jika", "juga",
  "kami", "ke", "kita", "lebih", "mampu", "memiliki", "minimal", "oleh",
  "pada", "para", "serta", "untuk", "yang",
  // Indonesian posting filler
  "baik", "kandidat", "kemampuan", "kerja", "pengalaman", "perusahaan",
  "posisi", "tahun", "tim",
  // French
  "au", "aux", "avec", "ce", "ces", "dans", "de", "des", "du", "elle", "en",
  "est", "et", "il", "la", "le", "les", "leur", "mais", "nous", "ou", "par",
  "pas", "plus", "pour", "qui", "que", "sa", "se", "ses", "son", "sont", "sur",
  "un", "une", "vos", "votre", "vous",
  // French posting filler
  "annee", "candidat", "competence", "entreprise", "equipe", "experience",
  "poste", "profil", "travail",
  // Spanish
  "al", "como", "con", "del", "el", "ella", "entre", "es", "esta", "este",
  "los", "las", "lo", "mas", "nuestro", "nuestra", "para", "pero", "por",
  "se", "si", "sin", "su", "sus", "tu", "tus", "una", "uno", "unos", "unas",
  "y",
  // Spanish posting filler
  "ano", "buscamos", "candidata", "conocimiento", "empresa", "equipo",
  "experiencia", "habilidad", "puesto", "requisito", "trabajo",
  // German
  "als", "am", "an", "auch", "auf", "aus", "bei", "das", "dein", "deine",
  "dem", "den", "der", "des", "die", "du", "ein", "eine", "einen", "einer",
  "fur", "im", "in", "ist", "mit", "nach", "oder", "sich", "sie", "sind",
  "sowie", "uber", "und", "unser", "unsere", "von", "wir", "zu", "zum", "zur",
  // German posting filler
  "aufgabe", "bewerbung", "erfahrung", "jahr", "kenntnis", "profil", "stelle",
  "team", "unternehmen",
  // Portuguese
  "ao", "aos", "as", "com", "da", "das", "do", "dos", "e", "em", "na", "nas",
  "no", "nos", "o", "os", "ou", "para", "pela", "pelo", "por", "se", "sua",
  "suas", "seu", "seus", "um", "uma", "voce",
  // Portuguese posting filler
  "anos", "area", "conhecimento", "empresa", "equipe", "experiencia", "vaga",
]);
