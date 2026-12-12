# Il periodo, la pausa e il capoverso

Nello scrivere da zero, decidi quando il lettore deve capire che cosa
sta succedendo. Una precisazione messa in fondo può cambiare il senso
di tutto quello che ha appena letto. In un racconto può essere proprio
l’effetto cercato. Per chi deve decidere se prendere un appartamento,
la stessa precisazione conviene darla subito.

> Dalla cucina si vedeva il mare, se si saliva su una sedia.

> Dalla cucina, per vedere il mare, bisognava salire su una sedia.

Nella prima versione il lettore fa in tempo a immaginarsi il panorama.
Nella seconda capisce presto quanto costi vederlo. Qui si poteva
scegliere la costruzione. Se la consegna riguarda solo l’interpunzione,
le parole e il loro ordine restano quelli di partenza.

## Dove si regge il periodo

Individua il verbo da cui dipende il seguito. Se tra soggetto e
predicato si è infilata una precisazione, prova a leggerli di seguito
senza l’inciso. In «Il turno del sabato, salvo nuove disposizioni,
finisce alle due» si ritrova subito «Il turno del sabato finisce alle
due». La lunghezza di un soggetto, da sola, non richiede una virgola
prima del verbo.

Ascolta invece che cosa succede quando il discorso riprende qualcosa
di già noto. «A quella cena, non ci sono mai andata» lascia in
sospeso per un istante il tema della cena, che il «ci» riprende.
«A quella cena non ci sono mai andata» si può dire d’un fiato.
Scegli in base alla battuta che precede e all’insistenza che serve
alla risposta. Non trattare ogni ripresa pronominale come un inciso.

Per seguire una successione concitata può bastare la coordinazione
per asindeto. «Cerco le chiavi, svuoto la borsa, rifaccio le scale.»
Il punto dopo ciascuna azione farebbe sentire ogni gesto per conto suo.
In un periodo con più gruppi di azioni e virgole interne, il punto e
virgola può distinguere un gruppo dall’altro. I due punti possono
svelare il perché di una frase rimasta in sospeso. Valuta ogni scelta
sul periodo intero, compreso il tono di ciò che viene dopo.

## Quando un segno cambia il fatto

«Marta chiama Dario» riferisce un’azione. «Marta, chiama Dario»
la chiede a Marta. Se il contesto non distingue fra resoconto e
istruzione, una virgola deciderebbe al posto di chi scrive.

«Conserva le ricevute che riportano il codice» seleziona le ricevute.
«Conserva le ricevute, che riportano il codice» presenta il codice
come una caratteristica di tutte quelle di cui si parla. Rileggi
allo stesso modo le condizioni, le eccezioni e le negazioni dopo aver
spostato una pausa. Conserva l’ambiguità voluta. Se una scelta incerta
cambia l’azione richiesta, segnala il dubbio separatamente.

## La pagina e le voci

Leggi insieme la fine del capoverso e l’inizio del successivo. Andare
a capo può far passare inosservato il legame fra una regola e la sua
eccezione, o dare un rilievo imprevisto a un commento di passaggio.
Quando cambia il luogo o salta un intervallo di tempo, verifica se
«qui», «allora» o un soggetto sottinteso hanno ancora un riferimento
sicuro. In una pagina di istruzioni tieni a vista il punto in cui il
lettore deve scegliere come proseguire.

Nel dialogo segui le convenzioni del testo per caporali, virgolette,
lineette e incisi. Di solito il cambio di interlocutore si riconosce
anche dal capoverso. Considera la differenza fra «disse» e un’azione
che si svolge in silenzio. Nell’esempio è chi si accinge a uscire a
pronunciare la prima battuta.

> «Vado io.» Si infilò il cappotto.
>
> «Torna prima che faccia buio.»

Spostando il gesto accanto alla seconda battuta, si rischia di
mettere il cappotto all’altra persona. Dopo un inciso lungo, verifica
anche a chi appartengono le parole che riprendono e a che punto si
chiude un’eventuale citazione interna.

Rispetta il supporto. In un avviso a due pubblici può servire un
capoverso per ciascuno. In una lettera breve saluto e congedo possono
essere gli unici stacchi. In Markdown controlla che righe vuote e
rientri non interrompano una citazione o cambino il livello di un
elenco. Conserva gli a capo intenzionali dei versi e la spaziatura
significativa del codice.

## Se si interviene solo sui segni

Conserva le parole nell’ordine dato, le maiuscole, gli accenti, gli
apostrofi e i trattini interni alle parole, gli a capo e la formattazione.
Rispetta numeri, segni algebrici, virgole decimali, orari, indirizzi,
codici e citazioni da riprodurre alla lettera. Se invece è richiesta
solo l’impaginazione, non intervenire sui segni. Per il ritmo, entro
i limiti concessi, prova a cambiare un solo punto di pausa e rileggi
anche la frase prima e quella dopo. Può bastare quello.

Per testi lunghi o confronti puntuali si può usare lo strumento locale
dalla cartella della skill, con file di testo semplice in UTF-8.

```sh
python3 -B -X utf8 scripts/cadence.py map bozza.txt
python3 -B -X utf8 scripts/cadence.py check prima.txt dopo.txt --exact-case --protect "7,50 €" --protect "R-3/A"
```

`map` separa i capoversi sulle righe vuote e stima la lunghezza delle
frasi. Le abbreviazioni possono alterare il conteggio. `check` confronta le
parole in ordine e, se corrispondono, mostra le differenze fra una
parola e l’altra, compresi gli spazi. Ripeti `--protect` per ogni
sequenza da conservare. Ometti `--exact-case` solo se puoi cambiare
maiuscole e minuscole e verifica ogni variazione.

Il codice di uscita 1 segnala una differenza da esaminare, il 2 un
problema con gli argomenti o i file. Anche con esito positivo rileggi
le pause cambiate, gli a capo e i confini delle citazioni. Una sequenza
protetta può ricorrere lo stesso numero di volte in un posto diverso.
I conteggi non indicano il ritmo da raggiungere né chi abbia scritto
il testo.
