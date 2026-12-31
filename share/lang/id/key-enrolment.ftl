
# machine translated (Indonesian), not yet reviewed by a person.

# Title of the Help topic about approving a driver's key.
key-enrol-title = Setujui kunci driver

# Words people might search for that topic by, in lower case, separated by spaces.
key-enrol-keywords = secure boot key mok enroll enrol blue screen password driver nvidia virtualbox camera dkms mokutil black screen layar biru kata sandi kunci kamera layar hitam

# First paragraph before the steps when the driver is NVIDIA's own.
key-enrol-why-nvidia = Driver NVIDIA sendiri dibangun di komputer, jadi Secure Boot tidak akan memuatnya sampai kuncinya disetujui. Lakukan sebelum memulai ulang, atau layar bisa tetap hitam.

# First paragraph before the steps when the driver is an add-on driver from the Apps page or the Terminal.
key-enrol-why-addon = Driver tambahan dibangun di komputer, jadi Secure Boot tidak akan memuatnya sampai kuncinya disetujui. Lakukan sebelum memulai ulang.

# Step 1: the password, made before the restart.
key-enrol-step1 = Buat kata sandi yang hanya berisi huruf dan angka. Layar biru memakai tata letak papan ketik Amerika, jadi simbol bisa berada di tombol lain. Tuliskan kata sandi itu.

# Step 2: the restart and how long the blue screen waits.
key-enrol-step2 = Mulai ulang. Layar biru bernama Enroll MOK muncul sebelum Trindle dimulai. Tekan sebuah tombol dalam sekitar 10 detik.

# Step 3: the first two screens.
key-enrol-step3 = Pilih Enroll MOK, lalu Continue.

# Step 4: the third screen and the password.
key-enrol-step4 = Pilih Yes, lalu ketik kata sandi.

# Step 5: the last screen.
key-enrol-step5 = Pilih Reboot. Driver dimuat saat komputer menyala kembali.

# Tip after the steps: what happens when the blue screen is missed and how to be asked again.
key-enrol-missed = Jika layar biru terlewat, komputer menyala tanpa driver, seperti sebelumnya. Untuk ditanya lagi, jalankan sudo mokutil --import /var/lib/dkms/mok.pub dan mulai ulang.
