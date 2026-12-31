
# machine translated (French), not yet reviewed by a person.

# Title of the Help topic about approving a driver's key.
key-enrol-title = Approuver la clé d'un pilote

# Words people might search for that topic by, in lower case, separated by spaces.
key-enrol-keywords = secure boot key mok enroll enrol blue screen password driver nvidia virtualbox camera dkms mokutil black screen démarrage sécurisé clé écran bleu mot de passe pilote caméra écran noir

# First paragraph before the steps when the driver is NVIDIA's own.
key-enrol-why-nvidia = Le pilote propriétaire de NVIDIA est compilé sur l'ordinateur, donc le démarrage sécurisé (Secure Boot) ne le chargera pas tant que sa clé n'est pas approuvée. Le faire avant de redémarrer, sinon l'écran risque de rester noir.

# First paragraph before the steps when the driver is an add-on driver from the Apps page or the Terminal.
key-enrol-why-addon = Un pilote complémentaire est compilé sur l'ordinateur, donc le démarrage sécurisé (Secure Boot) ne le chargera pas tant que sa clé n'est pas approuvée. Le faire avant de redémarrer.

# Step 1: the password, made before the restart.
key-enrol-step1 = Inventer un mot de passe composé uniquement de lettres et de chiffres. L'écran bleu utilise une disposition de clavier américaine, donc les symboles peuvent se trouver sur d'autres touches. Noter le mot de passe.

# Step 2: the restart and how long the blue screen waits.
key-enrol-step2 = Redémarrer. Un écran bleu intitulé Enroll MOK apparaît avant le démarrage de Trindle. Appuyer sur une touche dans les 10 secondes environ.

# SAFETY: needs a human review before it ships
# Step 3: the first two screens.
key-enrol-step3 = Choisissez Enroll MOK, puis Continue.

# Step 4: the third screen and the password.
key-enrol-step4 = Choisir Yes, puis saisir le mot de passe.

# Step 5: the last screen.
key-enrol-step5 = Choisir Reboot. Le pilote se charge au redémarrage de l'ordinateur.

# Tip after the steps: what happens when the blue screen is missed and how to be asked again.
key-enrol-missed = Si l'écran bleu est manqué, l'ordinateur démarre sans le pilote, comme avant. Pour une nouvelle demande, exécuter sudo mokutil --import /var/lib/dkms/mok.pub puis redémarrer.
