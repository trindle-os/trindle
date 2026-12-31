# Words said before a restart that leads into approving a driver's key (the blue Enroll MOK screen), for every path that leads there (src/common/key_enrolment.rs). Shown as steps in the Help topic "secure-boot-key" and wherever a driver that needs a key is offered.

## The steps (src/common/key_enrolment.rs)

# Title of the Help topic about approving a driver's key.
key-enrol-title = Approve driver key
# Words people might search for that topic by, in lower case, separated by spaces.
key-enrol-keywords = secure boot key mok enroll enrol blue screen password driver nvidia virtualbox camera dkms mokutil black screen
# First paragraph before the steps when the driver is NVIDIA's own.
key-enrol-why-nvidia = NVIDIA's own driver is built on the computer, so Secure Boot won't load it until its key is approved. Do it before restarting, or the screen may stay black.
# First paragraph before the steps when the driver is an add-on driver from the Apps page or the Terminal.
key-enrol-why-addon = An add-on driver is built on the computer, so Secure Boot won't load it until its key is approved. Do it before restarting.
# Step 1: the password, made before the restart.
key-enrol-step1 = Choose a password using only letters and numbers. The blue screen uses an American keyboard layout, so symbols may be on different keys. Write the password down.
# Step 2: the restart and how long the blue screen waits.
key-enrol-step2 = Restart. A blue screen called Enroll MOK appears before Trindle starts. Press a key within about 10 seconds.
# Step 3: the first two screens.
key-enrol-step3 = Choose Enroll MOK, then Continue.
# Step 4: the third screen and the password.
key-enrol-step4 = Choose Yes, then type the password.
# Step 5: the last screen.
key-enrol-step5 = Choose Reboot. The driver loads when the computer restarts.
# Tip after the steps: what happens when the blue screen is missed and how to be asked again.
key-enrol-missed = If the blue screen is missed, the computer starts without the driver, as before. To be asked again, run sudo mokutil --import /var/lib/dkms/mok.pub and restart.
