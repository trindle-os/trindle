# machine translated (German), not yet reviewed by a person.

# Title of the Help topic about approving a driver's key.
key-enrol-title = Treiberschlüssel bestätigen

# Words people might search for that topic by, in lower case, separated by spaces.
key-enrol-keywords = secure boot key mok enroll enrol schlüssel blauer bildschirm passwort kennwort treiber nvidia virtualbox kamera dkms mokutil schwarzer bildschirm

# First paragraph before the steps when the driver is NVIDIA's own.
key-enrol-why-nvidia = Der eigene Treiber von NVIDIA wird auf dem Computer gebaut, daher lädt Secure Boot ihn erst, wenn sein Schlüssel bestätigt ist. Vor dem Neustart erledigen, sonst bleibt der Bildschirm eventuell schwarz.

# First paragraph before the steps when the driver is an add-on driver from the Apps page or the Terminal.
key-enrol-why-addon = Ein Zusatztreiber wird auf dem Computer gebaut, daher lädt Secure Boot ihn erst, wenn sein Schlüssel bestätigt ist. Vor dem Neustart erledigen.

# Step 1: the password, made before the restart.
key-enrol-step1 = Ein Passwort nur aus Buchstaben und Ziffern ausdenken. Der blaue Bildschirm nutzt ein amerikanisches Tastaturlayout, daher können Sonderzeichen auf anderen Tasten liegen. Das Passwort notieren.

# Step 2: the restart and how long the blue screen waits.
key-enrol-step2 = Neu starten. Vor dem Start von Trindle erscheint ein blauer Bildschirm namens Enroll MOK. Innerhalb von etwa 10 Sekunden eine Taste drücken.

# Step 3: the first two screens.
key-enrol-step3 = Wähle Enroll MOK, dann Continue.

# Step 4: the third screen and the password.
key-enrol-step4 = Yes wählen, dann das Passwort eingeben.

# Step 5: the last screen.
key-enrol-step5 = Reboot wählen. Der Treiber wird geladen, wenn der Computer neu startet.

# Tip after the steps: what happens when the blue screen is missed and how to be asked again.
key-enrol-missed = Wird der blaue Bildschirm verpasst, startet der Computer wie bisher ohne den Treiber. Für eine erneute Abfrage sudo mokutil --import /var/lib/dkms/mok.pub ausführen und neu starten.
