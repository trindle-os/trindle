# machine translated (Turkish), not yet reviewed by a person.

# Title of the Help topic about approving a driver's key.
key-enrol-title = Sürücü anahtarını onayla

# Words people might search for that topic by, in lower case, separated by spaces.
key-enrol-keywords = secure boot key mok enroll enrol blue screen password driver nvidia virtualbox camera dkms mokutil black screen güvenli önyükleme anahtar mavi ekran parola şifre sürücü kamera siyah ekran

# First paragraph before the steps when the driver is NVIDIA's own.
key-enrol-why-nvidia = NVIDIA'nın kendi sürücüsü bilgisayarda derlenir, bu yüzden anahtarı onaylanana kadar Güvenli Önyükleme onu yüklemez. Yeniden başlatmadan önce onaylayın, yoksa ekran siyah kalabilir.

# First paragraph before the steps when the driver is an add-on driver from the Apps page or the Terminal.
key-enrol-why-addon = Eklenti sürücüsü bilgisayarda derlenir, bu yüzden anahtarı onaylanana kadar Güvenli Önyükleme onu yüklemez. Yeniden başlatmadan önce onaylayın.

# Step 1: the password, made before the restart.
key-enrol-step1 = Yalnızca harf ve rakam kullanarak bir parola belirleyin. Mavi ekran Amerikan klavye düzeni kullanır, bu yüzden simgeler başka tuşlarda olabilir. Parolayı bir yere yazın.

# Step 2: the restart and how long the blue screen waits.
key-enrol-step2 = Yeniden başlatın. Trindle başlamadan önce Enroll MOK adlı mavi bir ekran görünür. Yaklaşık 10 saniye içinde bir tuşa basın.

# Step 3: the first two screens.
key-enrol-step3 = Enroll MOK'u, ardından Continue'yu seçin.

# Step 4: the third screen and the password.
key-enrol-step4 = Yes'i seçin, sonra parolayı yazın.

# Step 5: the last screen.
key-enrol-step5 = Reboot'u seçin. Sürücü, bilgisayar yeniden başladığında yüklenir.

# Tip after the steps: what happens when the blue screen is missed and how to be asked again.
key-enrol-missed = Mavi ekran kaçırılırsa bilgisayar eskisi gibi sürücü olmadan başlar. Yeniden sorulması için sudo mokutil --import /var/lib/dkms/mok.pub komutunu çalıştırıp yeniden başlatın.
