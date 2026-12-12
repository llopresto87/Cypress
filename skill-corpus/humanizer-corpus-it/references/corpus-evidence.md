# Il corpus italiano

I 350 brani disponibili provengono da 34 opere di 28 autori. Il campione
di partenza comprende 500 brani di 42 autori tratti da 50 opere. Il
sorteggio tiene conto di autore e opera. Le parti riservate allo sviluppo
e alla verifica finale, di 75 brani ciascuna, restano fuori dalla skill.
Ogni passo riunisce capoversi interi per un totale di 120–260 parole.

L’attribuzione storica deriva dai dati bibliografici di Project Gutenberg.
Ogni scheda riporta fonte e impronte di controllo. Le indicazioni sui
diritti si riferiscono agli Stati Uniti. Sono possibili errori di trascrizione.
Grafia, lessico e punteggiatura d’epoca vanno situati nel loro contesto.

Le osservazioni O10–O18 in corpus-observations.json riguardano dodici
brani di dodici autori diversi. O10 segue la correzione di un equivoco
in De Amicis. O12 documenta le riprese di Pascoli. O16 esamina l’ironia
di Carducci e O18 il dialogo di Collodi. Confronta il passo pertinente
senza trasformarne la cadenza in una regola per l’italiano di oggi.

Dalla cartella della skill, python3 -B scripts/passage.py it elenca i
nove temi. Aggiungi il tema per ottenere il passo e i riscontri verificati.
Per un esempio dello stesso genere usa python3 -B scripts/prose_tools.py
select --language it --count 1 con l’eventuale opzione --genre.
I testi sono in assets/training-excerpts.jsonl. In training-profiles.json
i dati per genere descrivono il campione. La divisione automatica in frasi
è approssimativa e le frequenze non costituiscono prove di paternità.
