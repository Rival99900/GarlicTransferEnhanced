<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Κατεβάστε τα αποθηκευμένα παιχνίδια του PS5 στον υπολογιστή και ανεβάστε τα ξανά, χωρίς jailbreak.**

[![Total downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?style=for-the-badge&label=downloads&logo=github&color=2ea44f)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)
[![Latest release downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?style=for-the-badge&label=latest%20release&logo=github&color=0a84ff)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?style=for-the-badge&label=version&color=8a5cf6)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)

[![Windows](https://img.shields.io/badge/Windows-0078D4?style=flat-square&logo=windows&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-000000?style=flat-square&logo=apple&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Linux](https://img.shields.io/badge/Linux-FCC624?style=flat-square&logo=linux&logoColor=black)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Android](https://img.shields.io/badge/Android-3DDC84?style=flat-square&logo=android&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![iOS](https://img.shields.io/badge/iOS%20%2F%20iPadOS-007AFF?style=flat-square&logo=apple&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue?style=flat-square)](../LICENSE)
[![Based on GarlicTransfer](https://img.shields.io/badge/based%20on-GarlicTransfer%200.4.38-8a5cf6?style=flat-square)](https://github.com/earthonion/GarlicTransfer)

[![Support me on Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/rival960)

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | **Ελληνικά** | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Μετάφραση του [αγγλικού README](../README.md)· σε περίπτωση διαφοράς ισχύει η αγγλική έκδοση.*

Το GarlicTransfer Enhanced είναι fork του [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
του earthonion. Επικοινωνεί με το PS5 μέσω του πρωτοκόλλου Data Transfer της Sony
για να κατεβάζει τα αρχεία αποθήκευσης στον υπολογιστή, να τα επεξεργάζεστε και να
τα στέλνει πίσω σε κονσόλα με το πιο πρόσφατο firmware. Τα κλειδιά PPR προέρχονται
από τους εθελοντικούς workers του GarlicSaves ή από το δικό σας PS5 με jailbreak.

> [!NOTE]
> **Το PS5 πρέπει να έχει το πιο πρόσφατο firmware.** Μη χρησιμοποιείτε με αυτό το
> εργαλείο DNS που μπλοκάρει τους διακομιστές της Sony (ίδια σημείωση με το
> GarlicTransfer).

> [!IMPORTANT]
> Πρόκειται για ερευνητικό λογισμικό. **Κρατήστε αντίγραφο ασφαλείας των
> αποθηκεύσεών σας πριν το ανέβασμα.** Ένα ανέβασμα μπορεί να αντικαταστήσει ή να
> διαγράψει δεδομένα στην κονσόλα, και η διαδικασία σάς ζητά πρώτα να διαγράψετε
> τις αρχικές αποθηκεύσεις. Η σελίδα **Βοήθεια** της εφαρμογής εξηγεί γιατί.

> [!NOTE]
> Το GarlicTransfer Enhanced εγκαθίσταται δίπλα στο επίσημο GarlicTransfer. Στην
> πρώτη εκκίνηση αντιγράφει τις ρυθμίσεις του GarlicTransfer, τα αποθηκευμένα
> ονόματα λογαριασμών και τις συζεύξεις PS5. Οι αποθηκεύσεις πηγαίνουν στο
> `Documents/GarlicTransferEnhanced`· η σελίδα Βιβλιοθήκη προτείνει να αντιγράψει
> αυτές του `Documents/GarlicTransfer` (τα πρωτότυπα μένουν). Εξουσιοδοτήστε τη νέα
> εγκατάσταση μία φορά στις **Ρυθμίσεις → Oracle**.

<p align="center">
  <img src="../docs/images/console-classic.webp" alt="Console page: PS5 list with names, pairing and the Getting started checklist (Garlic Classic skin)" width="49%">
  <img src="../docs/images/upload-classic.webp" alt="Upload page: saves grouped by account, Refresh users, external save with PS5 or PS4 game ID" width="49%">
</p>
<p align="center">
  <img src="../docs/images/help-classic.webp" alt="Help page with search and questions grouped by topic" width="49%">
  <img src="../docs/images/console-chill-onion.webp" alt="Console page with the Chill Onion skin" width="49%">
</p>
<p align="center">
  <img src="../docs/images/save-editor-items.webp" alt="Save Editor" width="49%">
  <img src="../docs/images/guided-save.webp" alt="Guided Save" width="49%">
</p>

## Τι προσθέτει το Enhanced

Σε σύγκριση με το GarlicTransfer 0.4.38. Οι εκδόσεις του Enhanced ακολουθούν την
αρίθμηση του GarlicTransfer και μένουν πάνω από την τελευταία του έκδοση, γι' αυτό
η πρώτη είναι η **0.4.30**.

- **Φτιαγμένο για αρχάριους**
  - Το Garlic Classic είναι το προεπιλεγμένο θέμα.
  - Λίστα «Πρώτα βήματα» στη σελίδα Κονσόλα, βήματα «Πώς λειτουργεί» στις σελίδες
    Λήψη και Ανέβασμα, και σελίδα **Βοήθεια** με αναζήτηση (πρώτη μεταφορά,
    ασφάλεια, GarlicSaves, OFW και JB, αποθηκεύσεις PS4, Account ID, συνηθισμένα
    μηνύματα) μαζί με φόρμα **Αναφορά προβλήματος** που εξάγει αναφορά σφάλματος
    χωρίς προσωπικά στοιχεία.
  - Βοηθός στη σελίδα Ανέβασμα για την αντικατάσταση μιας αποθήκευσης που υπάρχει
    ήδη στο PS5 (κρατήστε αντίγραφο, διαγράψτε τη στο PS5, ανεβάστε).
  - Ευανάγνωστο, έγχρωμο αρχείο δραστηριότητας: κάθε βήμα της μεταφοράς με απλά
    λόγια (λήφθηκε η λίστα αποθηκεύσεων, έτοιμο για λήψη, στάλθηκαν οι
    αποθηκεύσεις, το PS5 κλείνει το Data Transfer), μια σαφής πρόταση για τα
    συνηθισμένα σφάλματα, γραμμές πρωτοκόλλου μόνο με «Εμφάνιση τεχνικών
    λεπτομερειών».
  - Επιβεβαιώσεις σε δικό της παράθυρο της εφαρμογής, στα χρώματα του θέματος,
    αντί για τα πλαίσια μηνυμάτων των Windows.
  - Διεπαφή σε 25 γλώσσες.
- **Οι αποθηκεύσεις κρατούν την ημερομηνία τους**: μια αποθήκευση που στάλθηκε στο
  PS5 δείχνει την πραγματική της ημερομηνία, όχι πια 1/1/1970, και η λήψη κρατά
  στο αρχείο την ημερομηνία του PS5.
- **Εξωτερικές αποθηκεύσεις PS4 με το κλειδί τους**: η **Προσθήκη εξωτερικής
  αποθήκευσης…** παίρνει μαζί την αποθήκευση και το `.bin` της και προσθέτει μόνη
  της το `.bin` που βρίσκεται δίπλα στην επιλεγμένη αποθήκευση, και με μεταφορά
  και απόθεση.
- **Σύζευξη που περιμένει την ουρά**: **Ρυθμίσεις → Η σύζευξη περιμένει έως** 5 έως
  30 λεπτά, σε υπολογιστή, Android και iOS· μια μεγάλη ουρά του GarlicSaves δεν τη
  διακόπτει πια.
- **Αποστολή μία προς μία**: κάθε αποθήκευση είναι ξεχωριστή μεταφορά, όποια
  αποτύχει δεν σταματά τις επόμενες, και το Ιστορικό ομαδοποιεί την ουρά.
- **Σύγκριση με τη Βιβλιοθήκη** μετά την Περιήγηση (μόνο στο PS5, μόνο σε αυτόν τον
  υπολογιστή, και στα δύο) με **Λήψη όσων λείπουν**· φίλτρα Βιβλιοθήκης (PS5 /
  PS4, μέγεθος) και ταξινόμηση· το αστέρι και η σημείωση μιας αποθήκευσης στη λίστα
  της Βιβλιοθήκης και στο Ιστορικό.
- **Λειτουργία δοκιμαστή** στη Βοήθεια για όσους δοκιμάζουν νέες εκδόσεις (δείτε
  το [φύλλο δοκιμαστή](../tests/TESTING-COMMUNITY.md))· σε Chromebook, η εφαρμογή
  εξηγεί ότι το PS5 δεν μπορεί να φτάσει τις εφαρμογές Linux και δίνει σύνδεσμο
  για την εφαρμογή Android.
- **Η δωρεάν ουρά του GarlicSaves ζωντανά**: μια γραμμή στις σελίδες Λήψη,
  Ανέβασμα και Βοήθεια δείχνει αν η δωρεάν ουρά είναι κλειστή, ανοιχτή ή
  γεμάτη, και πότε ξανανοίγει μια γεμάτη ουρά· οι κάρτες γίνονται πράσινες
  όταν ξανανοίξει. Όσο είναι κλειστή, οι μεταφορές σταματούν αμέσως με σαφές
  μήνυμα (τα μέλη του Priority Queue συνεχίζουν). Οι **Ρυθμίσεις → Oracle →
  Ρύθμιση PS5 με jailbreak…** στέλνουν τον βοηθό σε PS5 με jailbreak,
  δοκιμάζουν τα κλειδιά και τις υπηρεσίες αποθήκευσης και μετά στρέφουν την
  εφαρμογή σε αυτό.
- **Δεν βρίσκεται το PS5;** Η Βοήθεια ελέγχει σε πέντε βήματα (ίδιο δίκτυο με το
  PS5, τείχος προστασίας, ελεύθερες θύρες, IPv6 link-local, VPN), το καθένα
  πράσινο, πορτοκαλί ή κόκκινο με την ενέργειά του, καθώς και το PS5 στη
  διεύθυνσή του· στα Windows, η **Επιδιόρθωση δικτύου** διορθώνει τις συνήθεις
  αιτίες (ένα Άκυρο στο παράθυρο του Τείχους προστασίας των Windows, δημόσιο
  δίκτυο, παλιοί κανόνες φορητών εκδόσεων) με μία έγκριση διαχειριστή. Όταν ο
  δρομολογητής απορρίπτει τις αναζητήσεις σε όλο το δίκτυο, η εφαρμογή ρωτά κάθε
  διεύθυνση του δικτύου. Δείτε το [docs/network-setup.md](../docs/network-setup.md).
- **Σφάλματα που λένε τι να κάνετε**: απλός τίτλος και βήματα στη γλώσσα της
  διεπαφής, και μια απάντηση της Βοήθειας για τα συνηθισμένα σφάλματα· το **Ένας
  κωδικός στην οθόνη του PS5;** εξηγεί έναν κωδικό PS5 που πληκτρολογήσατε στη
  Βοήθεια, με σύνδεσμο προς την
  [αναζήτηση σφαλμάτων του GarlicSaves](https://garlicsaves.com/tools/error-lookup).
  Το αρχείο δραστηριότητας αποθηκεύεται και στον δίσκο, ένα αρχείο ανά εκκίνηση,
  και μια κατάρρευση αναφέρεται στην επόμενη εκκίνηση.
- **Οι ενημερώσεις εγκαθίστανται μόνες τους** (πρόγραμμα εγκατάστασης Windows,
  φορητό exe Windows, AppImage / .deb Linux, macOS): η εφαρμογή κατεβάζει τη νέα έκδοση, ελέγχει
  το άθροισμα ελέγχου, την εγκαθιστά και επανεκκινεί.
- **Παρακολουθεί το PS5**: μετά από κάθε μεταφορά και κάθε 30 δευτερόλεπτα σε
  αδράνεια, η εφαρμογή ελέγχει αν το επιλεγμένο PS5 απαντά ακόμη, ώστε η σύζευξη
  να ξαναδουλεύει αμέσως μετά την επανεκκίνηση του PS5.
- **Ξεκινά πιο γρήγορα και πιάνει λιγότερο χώρο**: από την 0.6.0 η εφαρμογή
  βασίζεται σε Tauri, Rust και TypeScript αντί για Electron. Το φορητό exe των
  Windows μίκρυνε από 113 MB σε 26 MB.
- **Τέλος τα κολλημένα ανεβάσματα**: αφού σταλούν οι αποθηκεύσεις, ένα PS5 που
  κλείνει το Data Transfer ολοκληρώνει το ανέβασμα αντί να μπλοκάρει την εφαρμογή
  με «another transfer is already running». Η κονσόλα που η εφαρμογή εξομοιώνει
  κατά τη μεταφορά δεν εμφανίζεται πια ως δεύτερο PS5.
- **Γρηγορότερα αντίγραφα και αποστολές**: **Αντίγραφο ασφαλείας όλων των
  αποθηκεύσεων** με ένα κλικ, και αποθέστε ένα αρχείο αποθήκευσης, φάκελο ή ZIP
  στη σελίδα Ανέβασμα, ακόμη και πριν από την Προετοιμασία ανεβάσματος. Κάθε όνομα
  αρχείου που στέλνει το PS5 διατηρείται (Phasmophobia, «.txt», «.json»…), όχι
  μόνο μερικές γνωστές καταλήξεις. Οι εξωτερικές αποθηκεύσεις δέχονται αναγνωριστικό
  παιχνιδιού PS5 (PPSA) ή PS4 (CUSA) και δείχνουν τα αρχεία και το μέγεθός τους·
  ένα ZIP αποθήκευσης μπορεί να έχει τα αρχεία του σε φάκελο. Η επιστροφή στη Λήψη
  ενώ προετοιμάζεται ανέβασμα κρατά τη λίστα αποθηκεύσεων ανοιχτή.
- **Λογική λίστα ανεβάσματος**: αποθηκεύσεις ομαδοποιημένες ανά χρήστη PS5, οι
  αποθηκεύσεις της Βιβλιοθήκης άλλου λογαριασμού κάτω από το όνομα εκείνου του
  λογαριασμού, και η **Ανανέωση χρηστών** διαβάζει έναν χρήστη που μόλις προστέθηκε
  στο PS5.
- **Ιστορικό** κάθε λήψης και ανεβάσματος (PS5, χρήστης, αποθηκεύσεις, ώρα, αιτία
  αποτυχίας) με **Λήψη / Αποστολή ξανά αυτών των αποθηκεύσεων**.
- **Το PS5 σας, τα ονόματά σας**: ένα όνομα και ένα χρώμα για κάθε PS5, και η
  **κατάσταση του GarlicSaves** (εργασίες σε αναμονή στην ουρά σας, workers σε
  σύνδεση) στην πλαϊνή στήλη, με πλήρες πάνελ στατιστικών ένα κλικ μακριά, που
  ανανεώνεται κάθε 5 δευτερόλεπτα: η δωρεάν ουρά (εργασίες σε αναμονή απέναντι στο
  όριο των 500, με κόκκινο όταν είναι γεμάτη ή κλειστή) ή, με το Priority Queue, οι
  εργασίες προτεραιότητάς σας, συν όλα τα νούμερα του GarlicSaves. Η πλαϊνή στήλη
  και το πάνελ δείχνουν την ίδια ουρά.
- **Εξηγημένα σφάλματα PS5**: όταν το PS5 τερματίζει μια μεταφορά με σφάλμα, το
  αρχείο καταγραφής και ένα παράθυρο δείχνουν τον κωδικό (π.χ. NW-102264), τι
  σημαίνει και τι να κάνετε. Το ανέβασμα αποθήκευσης που επανυπογράφηκε για άλλον
  λογαριασμό ζητά πρώτα επιβεβαίωση.
- **Ρυθμίσεις σε άλλον υπολογιστή** (εξαγωγή και εισαγωγή, ποτέ το κλειδί του
  GarlicSaves ή οι συζεύξεις), οποιοδήποτε **Account ID προστέθηκε με το χέρι**,
  συντομεύσεις πληκτρολογίου και αρχείο καταγραφής με αναζήτηση και φίλτρα.
- **Βιβλιοθήκη σε οποιονδήποτε δίσκο**: μια Βιβλιοθήκη σε δίσκο FAT32 ή exFAT
  (στικάκι USB, κάρτα SD) λειτουργεί· οι αποθηκεύσεις αντιγράφονται όπου ο δίσκος
  δεν μπορεί να συνδέσει αρχεία.
- **Διορθώσεις που στάλθηκαν στο upstream**
  - «Remember PS5 pairing»: μια σύζευξη που απορρίπτει το PS5 μπαίνει στην άκρη και
    η εφαρμογή κάνει ξανά σύζευξη, αντί να αποτυγχάνει σε κάθε εκκίνηση με
    «download backend exited with status 1»
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), στο GarlicTransfer 0.4.23).
  - Το ανέβασμα δεν αποτυγχάνει πια με «save manifest for entry … contains no
    files» όταν το PS5 αναρίθμησε τις αποθηκεύσεις του μετά τη λήψη σας
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), από το [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - Οι εκδόσεις για macOS περιέχουν δικό τους Python, και η εξουσιοδότηση μιας
    εγκατάστασης λειτουργεί ακόμη κι όταν δεν ανοίγει ο περιηγητής
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Το GarlicSaves Priority Queue στις Ρυθμίσεις**: δείτε αν ο λογαριασμός σας έχει
  προτεραιότητα, το πρόγραμμα, τις ημέρες που απομένουν, την ημερομηνία λήξης και
  την ανανέωση, και αποκτήστε, ανανεώστε, διαχειριστείτε ή ακυρώστε το σε παράθυρο
  της εφαρμογής, όπως στην κάρτα υποστηρικτή της εφαρμογής για iPhone.
- **Σαφή σφάλματα του μαντείου κλειδιών**: όταν το GarlicWorker σε PS5 με jailbreak
  δεν στέλνει κλειδιά («0/40 bytes»), η εφαρμογή κατονομάζει το μαντείο κλειδιών
  και προτείνει να το ελέγξετε ή να ενεργοποιήσετε ξανά τη **Χρήση απομακρυσμένου
  μαντείου**· οι Ρυθμίσεις → Oracle λένε από πού έρχονται τα κλειδιά όταν είναι
  ανενεργό.
- **Android**: ένα κλειδί υπογραφής για όλες τις εκδόσεις (οι ενημερώσεις
  εγκαθίστανται από πάνω από την 0.5.0), δικό του αναγνωριστικό εφαρμογής δίπλα σε
  αυτό του upstream, **Αντίγραφο ασφαλείας όλων** σε ZIP και επαναφορά, λήψεις που
  συνεχίζουν με σβηστή οθόνη και APK 1,4 MB.
- **Android**: το βήμα με το κουμπί λειτουργίας δουλεύει σε firmware PS5 14.40 και
  νεότερο, και οι **Τεχνικές λεπτομέρειες** στο αρχείο συνεδρίας (με **Αντιγραφή
  αρχείου καταγραφής**) δείχνουν πού σταματά μια μεταφορά.
- **Android για αρχάριους**: μια σελίδα **Βοήθεια** εξηγεί κάθε βήμα με
  σημειωμένα στιγμιότυπα οθόνης· σε τηλέφωνο με root, το **Παραχώρηση root**
  ανοίγει το αίτημα Magisk, KernelSU ή APatch που χρειάζεται το ανέβασμα· τα PS5
  βρίσκονται ακόμη και από εικονική μηχανή Android (αποθηκευμένα PS5, μετά κάθε
  διεύθυνση του δικτύου).
- **Ανέβασμα μέσω IPv4** σε PS5 με hardware ID 3 του οποίου ο προσαρμογέας δικτύου
  δεν έχει IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Πιο σταθερές εργασίες GarlicSaves**: ένας απασχολημένος ή στιγμιαία απρόσιτος
  διακομιστής δεν τερματίζει πια τη συνεδρία Data Transfer. Τα αιτήματα
  επαναλαμβάνονται με χρονικό όριο και οι σελίδες σφαλμάτων HTML συμπτύσσονται σε
  μία ευανάγνωστη γραμμή.
- **Τρέχει δίπλα στην επίσημη εφαρμογή** με δικό του φάκελο δεδομένων, προγράμματα
  εγκατάστασης και κανάλι ενημερώσεων· εισάγει τις ρυθμίσεις σας μία φορά και δεν
  προτείνει ποτέ έκδοση του upstream ως «ενημέρωση».
- **Κάρτα υποστήριξης στις Ρυθμίσεις** με τις σελίδες Ko-fi των ανθρώπων πίσω από
  το έργο.
- **Διάγνωση**: το `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) συγκρίνει δύο λήψεις
  της ίδιας αποθήκευσης, πλέον με την τρέχουσα δομή `Saves/` + `Transfer-Metadata/`.
- **Εγγενής έκδοση για iOS** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alpha) και η έκδοση για Android, δίπλα
  στην εφαρμογή επιφάνειας εργασίας.
- **Για προγραμματιστές**: `npm run verify` (έλεγχος σύνταξης, ESLint, έλεγχος των
  κοινών καθολικών μεταβλητών του renderer, δοκιμές Node, Python και του εγγενούς
  worker), ένας [οδηγός αρχιτεκτονικής](../docs/ARCHITECTURE.md) και ένα
  [αρχείο αλλαγών](../CHANGELOG.md).

## Δυνατότητες

- Εύρεση κονσολών PS5 στο δίκτυο ή εισαγωγή διεύθυνσης IP με το χέρι.
- Σύζευξη ενός PS5 μία φορά και μετά περιήγηση στις αποθηκεύσεις του από την
  αρχική οθόνη.
- Λήψη μίας ή πολλών αποθηκεύσεων· η συνεδρία μπορεί να μείνει ανοιχτή.
- Ανέβασμα πολλών αποθηκεύσεων μαζί στον χρήστη που επιλέγετε.
- Τοπική βιβλιοθήκη με αναζήτηση, εισαγωγή, εξαγωγή και εξαγωγή αποκρυπτογραφημένου
  ZIP.
- Επεξεργαστής αποθηκεύσεων: αποκρυπτογράφηση, επεξεργασία αρχείων, κρυπτογράφηση,
  επανυπογραφή για άλλον λογαριασμό, ReRegion.
- **Αντίγραφα στο cloud** (PC, Android, iOS): τα μέλη της GarlicSaves Priority Queue έχουν 25 GB
  για κρυπτογραφημένες αποθηκεύσεις online, χωρίς PlayStation Plus. Τα αρχεία
  πηγαίνουν στο GarlicSaves, ποτέ στη Sony.
- **Επιλογή αποθηκεύσεων**: στη σελίδα Λήψη, η «Επιλογή αποθηκεύσεων…» δείχνει
  τις αποθηκεύσεις ενός παιχνιδιού και κατεβάζει μόνο όσες θέλετε. **Κινούμενοι
  οδηγοί** δείχνουν τι να κάνετε στο PS5, και η **γραμμή προόδου** στην κορυφή
  (και σε Android και iOS) ακολουθεί κάθε βήμα.
- Σελίδα **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (αποθηκεύσεις PS4 και PS5).
  Χαρακτηριστικά, όλα τα αντικείμενα με εικόνα 3D, αποθήκη, αρχηγοί,
  ικανότητες και γρήγορες αλλαγές: λειτουργία θεού, άπειρα πυρομαχικά, όσα
  ζητά ένα τρόπαιο. Κάθε αλλαγή εμφανίζεται σε λίστα και αναιρείται πριν από
  την εγγραφή. Με βάση τους επεξεργαστές των
  [@sekhnat](https://github.com/sekhnat), [@Noxde](https://github.com/Noxde),
  [@NotHGM](https://github.com/NotHGM) και
  [@alfizari](https://github.com/alfizari)· οι υπόλοιποι είναι δικοί μας,
  δείτε [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: τα αυτοκίνητα του γκαράζ σε 3D (προσθήκη, εξαρτήματα,
    φινίρισμα, πινακίδα) και η εμφάνιση άλλων χαρακτήρων. **God of War**:
    ρούνοι με επεξεργάσιμα στατιστικά. **Bloodborne**: πέτρες αίματος, Gem
    Forge, δισκοπότηρα.
  - **GTA V**: χρήματα, όπλα, ρούχα, 809 οχήματα (και του GTA Online) με χρώμα
    και εξαρτήματα, αποστολές, Strangers and Freaks, Director Mode.
  - Οι αποθηκεύσεις της Βιβλιοθήκης εμφανίζονται ανά λογαριασμό και θέση, με
    το όνομα του χρήστη PS5.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Αυτή είναι μια τροποποιημένη έκδοση, όχι η επίσημη: ο δημιουργός της δεν την φτιάχνει, δεν την ελέγχει και δεν την υποστηρίζει.
- Σελίδα **Καθοδηγούμενη αποθήκευση**: αντικαταστήστε μια αποθήκευση του PS5
  με μία της κοινότητας (Save DB του GarlicSaves) ή με τη δική σας, αφού
  κρατηθεί αντίγραφο του πρωτοτύπου. Με τοπικό worker (PS5 με jailbreak) όλα
  μένουν στο δίκτυό σας, χωρίς λογαριασμό GarlicSaves· μόνο η αναζήτηση
  αποθηκεύσεων της κοινότητας επικοινωνεί με το GarlicSaves, και μόνο όταν τη
  ζητήσετε.
- Θέματα (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) και
  πρόσθετα της κοινότητας, δείτε το [SKINS.md](../docs/SKINS.md).
- Διεπαφή σε 25 γλώσσες: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil και Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 και 繁體中文.
- Ονόματα παιχνιδιών PS4/PS5 χωρίς σύνδεση χάρη στο
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: λίστα μόνο για ανάγνωση των αντικειμένων στο κουτί, τις
  τσάντες και τα σετ εξοπλισμού κάθε κυνηγού, όταν ανοίγετε το `data001Slot.bin`
  στον επεξεργαστή αποθηκεύσεων
  ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), χωρίς τον βοηθό
  Ollama).

## Λήψη

Πάρτε την πιο πρόσφατη έκδοση από τη [σελίδα εκδόσεων](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Σύστημα | Αρχείο |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (εγκατάσταση) ή `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (χωρίς εγκατάσταση, εκτελείται από οποιονδήποτε φάκελο· η πρώτη εκκίνηση μιας έκδοσης την αποσυμπιέζει μία φορά, οι επόμενες είναι άμεσες) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (το ανέβασμα χρειάζεται root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alpha, υπογραφή ad hoc: εγκαταστήστε το με SideStore, AltStore, Sideloadly ή iloader) |

Η εφαρμογή iOS δημιουργείται από το [`ios/`](../ios/README.md). Την ξεκίνησε ο [@jxzvyy](https://github.com/jxzvyy) (πρώην jxz4y), που σταμάτησε να την αναπτύσσει τον Δεκέμβριο του 2026: από την έκδοση 0.6.4 συντηρείται εδώ ([οδηγός συντήρησης](../ios/MAINTAINER_GUIDE.md)). Έχει τον ίδιο αριθμό έκδοσης με τις άλλες εφαρμογές και βρίσκει τις ενημερώσεις της στις εκδόσεις αυτού του αποθετηρίου. Τα Angel Garlic και Enhanced Garlic διατίθενται ως εναλλακτικά εικονίδια.

> **Έχετε την 0.6.3 ή παλαιότερη;** Εγκαταστήστε μία φορά την 0.6.4 από πάνω: η εφαρμογή έψαχνε ενημερώσεις σε αποθετήριο που δεν υπάρχει πια. Οι αποθηκεύσεις και οι ρυθμίσεις μένουν.

Για να λαμβάνετε τις ενημερώσεις στο iPhone, ανοίξτε στο iPhone ένα από αυτά τα
κουμπιά για να προσθέσετε την πηγή στην εφαρμογή υπογραφής σας:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>URL πηγής για αντιγραφή με το χέρι</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Αν η παλιά πηγή του jxz4y υπάρχει ακόμη στην εφαρμογή υπογραφής σας, αφαιρέστε την: δεν απαντά πια, και μια εφαρμογή υπογραφής μπορεί να αρνηθεί δεύτερη πηγή για την ίδια εφαρμογή.
- Το AltStore PAL δεν υποστηρίζεται· χρησιμοποιήστε AltStore Classic ή SideStore.
- Τα Sideloadly και iloader εγκαθιστούν αντί γι' αυτό το IPA από την έκδοση (χωρίς
  πηγή).

</details>

Το πρόγραμμα εγκατάστασης Windows, το φορητό exe και το AppImage / `.deb` / macOS ενημερώνονται μόνα
τους από το μήνυμα κατά την εκκίνηση ή από το **Έλεγχος για ενημερώσεις** στο κάτω
μέρος των Ρυθμίσεων.

Χρειάζεστε ένα PS5 και έναν υπολογιστή στο ίδιο τοπικό δίκτυο, καθώς και
λογαριασμό GarlicSaves ή PS5 με jailbreak για το τοπικό μαντείο.

> **GarlicSaves**: Η δωρεάν ουρά χωρά έως 500 εργασίες σε αναμονή, κοινές για
> όλους. Όταν γεμίσει, κλείνει για λίγο και ανοίγει ξανά μόνη της. Οι εργασίες
> με προτεραιότητα έχουν ξεχωριστή ουρά. Η σύζευξη και οι μεταφορές
> χρησιμοποιούν κλειδιά PPR: προς το παρόν 15 είναι δωρεάν κάθε 12 ώρες. Η
> σελίδα Account του GarlicSaves δείχνει πόσα απομένουν. Το cloud περιλαμβάνεται
> στο μηνιαίο πρόγραμμα με ανανέωση και στα προγράμματα 65 ημερών, 4 μηνών και 1
> έτους. [Priority Queue](https://garlicsaves.com/donate/priority).

## Γρήγορη εκκίνηση

Η λίστα **Πρώτα βήματα** στη σελίδα Κονσόλα σάς καθοδηγεί σε αυτά τα βήματα και
κάνει πράσινο κάθε βήμα που ολοκληρώνεται:

1. Στις **Ρυθμίσεις → Oracle**, πατήστε **Εξουσιοδότηση αυτής της εγκατάστασης**
   και εγκρίνετέ τη με τον λογαριασμό σας στο
   [GarlicSaves](https://garlicsaves.com/register).
2. Στη σελίδα **Κονσόλα**, πατήστε **Εύρεση PlayStation**, επιλέξτε την κονσόλα
   σας και κάντε σύζευξη.
3. Με τη **Λήψη** αντιγράφετε αποθηκεύσεις στον υπολογιστή και με το **Ανέβασμα**
   τις στέλνετε πίσω. Για να αντικαταστήσετε μια αποθήκευση που υπάρχει ήδη στο
   PS5, χρησιμοποιήστε το **Αντικατάσταση αποθήκευσης που υπάρχει ήδη στο PS5 μου**
   στη σελίδα Ανέβασμα.

**Στο Android**, πατήστε το **?** επάνω (ή το **Νέος εδώ; Δείτε πώς λειτουργεί**
στην Εξερεύνηση): η σελίδα Βοήθεια περνά από κάθε βήμα με σημειωμένα
στιγμιότυπα. Η λήψη λειτουργεί χωρίς root· το ανέβασμα χρειάζεται root, και το
**Παραχώρηση root** στη σελίδα Ανέβασμα ανοίγει το αίτημα root (Magisk, KernelSU ή
APatch). Σε εικονική μηχανή Android, πληκτρολογήστε τη διεύθυνση IP του PS5 αν η
αναζήτηση δεν βρει τίποτα.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

Ο [οδηγός χρήσης](../docs/USER-GUIDE.md) καλύπτει κάθε βήμα, το Account ID και τις
επιλογές σύζευξης, τα ανεβάσματα, την τοπική βιβλιοθήκη και την αντιμετώπιση
προβλημάτων.

<details>
<summary><b>Αρχείο δραστηριότητας</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Η δωρεάν ουρά του GarlicSaves ζωντανά</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Ρυθμίσεις: GarlicSaves Priority Queue</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Ρυθμίσεις → Oracle: ρύθμιση PS5 με jailbreak</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>Στατιστικά GarlicSaves (κάθε 5 δευτερόλεπτα)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Ρυθμίσεις: υποστηρίξτε το έργο</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Δημιουργία από τον πηγαίο κώδικα

Απαιτήσεις: Rust, Node.js 22+ (συνιστάται το 22), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Εντολή | Σκοπός |
| --- | --- |
| `npm run verify` | Όλα τα παρακάτω, όπως στο CI. |
| `npm run lint` | ESLint και έλεγχος των κοινών καθολικών μεταβλητών του renderer. |
| `npm test` | Δοκιμές Node, PowerShell (αν είναι εγκατεστημένο), Python και του εγγενούς worker. |
| `npm run preview` | Η διεπαφή σε περιηγητή στο http://127.0.0.1:4173/ με προσομοιωμένες κονσόλες και αποθηκεύσεις (`?language=el`, `&page=settings`, `&skin=cmp`· άλλη θύρα: `npm run preview -- 4174`). Δεν συνδέεται ποτέ σε PS5 και δεν γράφει το `config.ini`. |
| `npm run dist` / `dist:portable` | Προγράμματα εγκατάστασης (δείτε το [build/windows/build.bat](../build/windows/build.bat) για το ενσωματωμένο Python των Windows). |

Στο Linux, τα ανεβάσματα ανοίγουν τις θύρες 1004–1006 μέσω `pkexec` (PolicyKit)·
μην εκτελείτε όλη την εφαρμογή ως root.

Δομή του έργου:

| Φάκελος | Περιεχόμενο |
| --- | --- |
| `src-tauri/`, `src/` | Εφαρμογή επιφάνειας εργασίας· το `src/enhanced/` περιέχει ό,τι προσθέτει το GarlicTransfer Enhanced |
| `poc/` | Backend σε Python (πρωτόκολλο Data Transfer, βιβλιοθήκη, επεξεργαστής αποθηκεύσεων) |
| `android/`, `ios/` | Εκδόσεις για κινητά |
| `build/` | Πόροι πακεταρίσματος (εικονίδια, Linux, macOS, `build/windows/`) |
| `scripts/` | Έλεγχοι, εργαλεία μετάφρασης, εκτέλεση δοκιμών |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Δοκιμές· το `tests/TESTING-COMMUNITY.md` είναι το φύλλο για τους δοκιμαστές |
| `readme/` | Αυτό το README στις άλλες 24 γλώσσες της εφαρμογής |
| `examples/` | Παραδείγματα και πρότυπο θεμάτων |
| `docs/` | Οδηγός χρήσης, αρχιτεκτονική, μορφή θεμάτων, αναφορές |

Οι ρυθμίσεις, τα διαπιστευτήρια GarlicSaves, οι αποθηκεύσεις και τα αρχεία
καταγραφής σας (`config.ini`, `dt_downloads/`, `*.log`) αγνοούνται από το Git,
οπότε δεν καταλήγουν ποτέ σε commit.

Το [docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) εξηγεί πώς συνεργάζονται η
εφαρμογή Tauri, το backend σε Python και τα μαντεία, και πώς συγχωνεύονται οι
νέες εκδόσεις του GarlicTransfer.

## Υποστηρίξτε το έργο

Το GarlicTransfer Enhanced είναι δωρεάν. Αν έσωσε την πρόοδό σας, μπορείτε να
υποστηρίξετε τους ανθρώπους που το κάνουν δυνατό:

| Ποιος | Τι κάνει | Υποστήριξη |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves και η φιλοξενία του | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Ουρά εθελοντικών workers | [Priority Queue](https://garlicsaves.com/donate/priority) (γρηγορότερες εργασίες· στην εφαρμογή: Ρυθμίσεις → GarlicSaves Priority Queue) |

Οι ίδιοι σύνδεσμοι υπάρχουν στις **Ρυθμίσεις → Υποστηρίξτε το έργο**.

## Ευχαριστίες

Το GarlicTransfer Enhanced υπάρχει χάρη στο GarlicTransfer και στους παρακάτω
ανθρώπους. Κάθε έκδοση τους αναφέρει επίσης.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves και το δίκτυο εθελοντικών workers
  ([Ko-fi](https://ko-fi.com/earthonion)). Το εικονίδιο της εφαρμογής είναι μια
  εκσυγχρονισμένη αναπαράσταση του σκόρδου του GarlicSaves από το
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): θέματα, η διάταξη CMP, ο επεξεργαστής αποθηκεύσεων και
  πολλά ακόμη στο upstream, καθώς και το
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) στο Enhanced
  (Σύζευξη / Νέα σύζευξη / Διαγραφή, αρχεία του επεξεργαστή εκτός AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): η εφαρμογή iOS ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) έως την έκδοση 0.4.30 του [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) και ο οδηγός συντήρησής της· τώρα τη συντηρεί ο [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): το [ReRegion](https://github.com/m2k7m/re-region-web), που χρησιμοποιεί η εφαρμογή iOS.
- **nobunaga_ita** (Discord): δοκιμάζει τον τοπικό worker σε PS5 με jailbreak.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Συνεισφέροντες του upstream: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) και όλοι όσοι ανέφεραν προβλήματα ή έστειλαν αρχεία καταγραφής στο Discord.
- Pull requests που συγχωνεύτηκαν στο Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), ο αναγνώστης αποθέματος του Wilds από το
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Ονόματα αντικειμένων του Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) του [@kvasszn](https://github.com/kvasszn).
- Επεξεργαστές αποθηκεύσεων: Dark Souls I, II και III, Elden Ring και Nightreign από τον [@alfizari](https://github.com/alfizari) (Apache-2.0 και MIT), ξαναγραμμένοι στο `src-tauri/core/src/save_editors/`.
- Δεδομένα τίτλων PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) του [@andshrew](https://github.com/andshrew) (MIT).

## Άδεια

GPL-3.0, όπως το GarlicTransfer. Δείτε το [LICENSE](../LICENSE). Τα ενσωματωμένα
δεδομένα τίτλων διατηρούν τη δική τους άδεια MIT
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
