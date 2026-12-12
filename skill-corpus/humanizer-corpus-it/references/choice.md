# Confrontare due stesure

Se la domanda riguarda il sottinteso, vai direttamente a **Che cosa si
capisce alla prima lettura**.

Usa il confronto solo se servono due versioni, una scelta editoriale
o una prova esplicita. Consegna la stessa richiesta, con gli stessi dati
e l’eventuale campione, a due contesti separati. Uno segue il percorso
ordinario, l’altro prova l’[alternativa](composition.md). Se hai già i due
testi, lavora direttamente su quelli.

## Che cosa si capisce alla prima lettura

Usa questa prova quando l’utente vuole sapere che cosa arriva a chi legge,
anche se c’è un solo testo. Tieni da parte il fatto da intuire e l’eventuale
dubbio da lasciare aperto. A chi legge per la prima volta dai soltanto
il brano. Chiedi che cosa pensa sia successo e da quali parole lo ricava.
Lascia che dica anche dove è rimasto in dubbio. Affida ogni stesura a un
lettore diverso. Se conosci già la consegna e lavori da solo, presenta
la tua lettura come una valutazione personale.

Metti che una ragazza voglia nascondere al padre di essere già stata
a casa della fidanzata di lui.

> «Il bagno è in fondo», disse la padrona di casa.
>
> «Lo so.»

A chi legge può venire in mente che dal corridoio si veda la porta.
Basta darle il tempo di tradirsi su un particolare.

> «Papà, per tirare l’acqua devi tenere premuto finché…»
>
> Si voltò verso la padrona di casa. «Era così anche da noi.»

Se il lettore ha colto la visita precedente e si domanda se il padre
ci sia cascato, il dubbio può restare. Se si è perso il fatto che conta,
cerca dove la sua lettura imbocca un’altra strada. Se non è chiaro chi
ha visto o sentito qualcosa, prova a ripetere il nome nel punto in cui
si perde il soggetto. Se invece il lettore ha capito il gesto e ne dà
un’altra spiegazione plausibile, chiediti che cosa saprebbe riconoscere
proprio quel personaggio.

Intervieni nei limiti della consegna. Per un fatto vero l’indizio deve
venire dalle fonti. L’interpretazione di chi legge non basta a confermarlo.

### Prova facoltativa su file

Dalla cartella della skill usa file di testo UTF-8 e una cartella nuova.
Dopo il file con le intenzioni dell’autore puoi indicare uno o più brani.

```sh
python3 -B scripts/first_read.py prepare letture intento.txt brano.txt
python3 -B scripts/first_read.py reveal letture
```

Tra i due comandi mostra a ciascun lettore soltanto il contenuto del
suo file JSON dal nome casuale. Tieni per te `private.json` e `answers.json`.
Riporta per intero ogni risposta in `answers.json` accanto al codice
corrispondente. Il secondo comando controlla i file dei brani e restituisce
le letture nell’ordine dei testi iniziali, con l’intento dell’autore.
Il programma non invia nulla e non può garantire l’indipendenza dei lettori.
Tieni in locale i materiali privati. Consegna solo quanto richiesto.

## Criteri di scelta

Verifica prima i punti in cui una formulazione più vivace cambia il senso.
Un invito può diventare un impegno e un imperfetto può far sembrare abituale
un’azione avvenuta una sola volta. Escludi la stesura che introduce un
errore sostanziale. Se il difetto è presente in entrambe, correggilo prima
di considerarle utilizzabili.

Rileggi il punto decisivo con la frase che lo precede e quella che segue.
Quale voce ha motivo di dirlo proprio così a questa persona? Scegli una
stesura intera. Se sono equivalenti, conserva l’ordinaria. In una prova
in un solo contesto dichiara che la scelta è una propria valutazione.

## Preparazione dei file

Per nascondere le etichette prepara tre file di testo UTF-8 e una cartella
di destinazione nuova. Esegui dalla cartella della skill.

```sh
python3 -B scripts/compare_drafts.py prepare consegna.txt ordinaria.txt alternativa.txt verifica
```

Mostra al lettore soltanto verifica/editor.json. Conserva separatamente
verifica/private.json. Per recuperare la scelta esegui il comando seguente,
sostituendo B con A oppure tie quando occorre.

```sh
python3 -B scripts/compare_drafts.py resolve verifica B
```

Blocca il giudizio prima di consultare eventuali voti precedenti.
Per una ricerca segui il [protocollo](evaluation.md).

## Quando servono alternative davvero diverse

Togli per un momento i nomi. Se in entrambe le storie il corriere
sbaglia citofono, sveglia un neonato e per rimediare si mette a cantare,
cambiare la canzone lascia intatta la scena. Se puoi inventare, riparti
da ciò che accade a un altro personaggio. Chi aspettava quel corriere
magari è ancora alla finestra. In un ricordo vero rispetta i fatti anche
se le due stesure finiscono per somigliarsi.

Per localizzare le riprese di parole in più testi puoi usare questo
confronto facoltativo su file UTF-8. Se temi di aver ripreso alla lettera
una frase da un campione di voce, metti il campione fra i testi da
confrontare e tienilo fuori dal file della consegna.

```sh
python3 -B scripts/echoes.py consegna.txt prima.txt seconda.txt
```

Il risultato numera i testi da uno e li confronta a coppie. Segnala
sequenze comuni di cinque parole e numeri in cifre che mancano nella
consegna. Ignora maiuscole e punteggiatura, separa le parole anche
all’apostrofo e riunisce le corrispondenze sovrapposte. Rileggi nei testi
i punti indicati. Una formula di saluto può essere identica per buone
ragioni. Una scena può tornare identica senza una sola frase in comune.

## Una seconda lettura delle varianti

Se ti chiedono di mettere a confronto due stesure da vicino, torna alla
frase che ti ha fatto propendere per una delle due. Quanto hai dovuto
metterci di tuo per crederle? In un resoconto prova a immaginare gli stessi
fatti con una spiegazione diversa. Se reggono ancora, verifica che a dare
per certa la prima spiegazione sia la fonte.

In un quaderno di ricette, accanto alle dosi per sei persone, qualcuno
ha scritto a matita quelle per due. «Da quando i figli erano andati via
di casa, mia nonna cucinava per due» fa sentire chi manca a tavola. Ma
dal quaderno non si ricava nemmeno di chi sia la grafia. Se chi scrive
ricorda la nonna ai fornelli, cerca nel ricordo fin dove ci si può spingere.

In un racconto di fantasia guarda da che cosa il lettore capisce quello
che gli lasci indovinare. Se in una stesura l’uomo ha conservato il foglio
dei turni e nell’altra il grembiule, in tutte e due affidi a un ricordo materiale
il compito di rivelare che un tempo lavorava lì. Per un’altra via puoi
lasciarlo a tavola con gli altri clienti.

> Dal tavolo d’angolo una signora alzò un dito. Lui era già in piedi,
> con il tovagliolo sull’avambraccio, quando sua moglie lo tirò per la giacca.
>
> «Guarda che stasera paghiamo anche noi.»

Il gesto può tradire il mestiere. Se conta che l’uomo abbia lavorato
proprio in quel locale, occorre un indizio che lo leghi a quel posto.
Ferma la spiegazione dove comincia il dubbio che l’autore vuole lasciare.
Tieni per te il confronto quando ti chiedono solo il testo.
