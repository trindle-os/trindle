# machine translated (Russian), not yet reviewed by a person.

# Title of the Help topic about approving a driver's key.
key-enrol-title = Одобрение ключа драйвера

# Words people might search for that topic by, in lower case, separated by spaces.
key-enrol-keywords = secure boot key mok enroll enrol blue screen password driver nvidia virtualbox camera dkms mokutil black screen безопасная загрузка ключ синий экран пароль драйвер камера чёрный экран

# First paragraph before the steps when the driver is NVIDIA's own.
key-enrol-why-nvidia = Собственный драйвер NVIDIA собирается на компьютере, поэтому Secure Boot не загрузит его, пока ключ не одобрен. Сделайте это до перезагрузки, иначе экран может остаться чёрным.

# First paragraph before the steps when the driver is an add-on driver from the Apps page or the Terminal.
key-enrol-why-addon = Дополнительный драйвер собирается на компьютере, поэтому Secure Boot не загрузит его, пока ключ не одобрен. Сделайте это до перезагрузки.

# Step 1: the password, made before the restart.
key-enrol-step1 = Придумайте пароль только из букв и цифр. На синем экране американская раскладка клавиатуры, поэтому символы могут быть на других клавишах. Запишите пароль.

# Step 2: the restart and how long the blue screen waits.
key-enrol-step2 = Перезагрузите компьютер. Перед запуском Trindle появится синий экран Enroll MOK. Нажмите клавишу в течение примерно 10 секунд.

# Step 3: the first two screens.
key-enrol-step3 = Выберите Enroll MOK, затем Continue.

# Step 4: the third screen and the password.
key-enrol-step4 = Выберите Yes, затем введите пароль.

# Step 5: the last screen.
key-enrol-step5 = Выберите Reboot. Драйвер загрузится после перезагрузки компьютера.

# Tip after the steps: what happens when the blue screen is missed and how to be asked again.
key-enrol-missed = Если синий экран пропущен, компьютер запустится без драйвера, как раньше. Чтобы запрос появился снова, выполните sudo mokutil --import /var/lib/dkms/mok.pub и перезагрузите компьютер.
