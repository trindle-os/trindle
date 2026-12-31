# SAFETY: needs a human review before it ships
# machine translated (Hindi), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = कीरिंग शुरू करें

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = कीरिंग अनलॉक करें

# SAFETY: needs a human review before it ships
# Heading over the password box, and the tip shown in the box while it is empty.
keyring-password = पासवर्ड

# SAFETY: needs a human review before it ships
# Main button at the bottom of the password window that checks the password.
keyring-unlock = अनलॉक करें

# SAFETY: needs a human review before it ships
# Button at the bottom of the password window that closes it without unlocking.
keyring-cancel = रद्द करें


# Shown under the password box while the password is being checked.
keyring-checking = जाँच हो रही है…

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = एक प्रोग्राम किसी पासवर्ड को सुरक्षित रखना चाहता है। कीरिंग शुरू करने के लिए लॉगिन पासवर्ड लिखें। इसके बाद वह लॉगिन पर अपने-आप खुलती है।

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = लॉगिन पासवर्ड वह नहीं है जिससे कीरिंग बनी थी। पुराना पासवर्ड एक बार लिखें। इसके बाद कीरिंग लॉगिन पर अपने-आप खुलती है।

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = लॉगिन पर कोई पासवर्ड नहीं लिखा गया (फ़िंगरप्रिंट या अपने-आप लॉगिन), इसलिए कीरिंग अपने-आप नहीं खुल सकी। लॉगिन पासवर्ड लिखें।

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = एक प्रोग्राम को सहेजा हुआ पासवर्ड चाहिए। कीरिंग अनलॉक करने के लिए लॉगिन पासवर्ड लिखें।

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = कीरिंग बंद हो गई है

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = कीरिंग का पासवर्ड गलत है

# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = कीरिंग फ़ाइल खराब है, इसलिए Trindle ने उसमें कोई बदलाव नहीं किया

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = लॉगिन पासवर्ड गलत है

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = पासवर्ड गलत है।

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = पुरानी कीरिंग बंद नहीं हुई।

# Said when the keyring is locked and cannot be used.
keyring-error-locked = कीरिंग बंद (लॉक) है

# SAFETY: needs a human review before it ships
# Said when the password given does not open the keyring.
keyring-error-wrong-password = कीरिंग का पासवर्ड गलत है

# Said when the collection or item asked for is not there.
keyring-error-no-such = वह आइटम मौजूद नहीं है

# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = कीरिंग फ़ाइल खराब है


# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = { $program } ने माँगा है

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = कीरिंग शुरू हो रही है। फिर कोशिश करें।

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = एक प्रोग्राम जो खुद को { $name } कहता है

# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = कीरिंग उस पासवर्ड के कुछ अक्षर इस्तेमाल नहीं कर सकती।

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = कीरिंग Trindle के नए संस्करण ने बनाई है, इसलिए बदली नहीं गई

# Said when the keyring could not be written because the disk is full.
keyring-error-full = डिस्क भरी है, इसलिए कीरिंग नहीं बदली गई

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = होम फ़ोल्डर में लिखा नहीं जा सकता, इसलिए कीरिंग नहीं बदली गई

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = कीरिंग लिखी नहीं जा सकी, इसलिए वह जैसी थी वैसी ही है
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = कीरिंग को रखने के लिए कोई फ़ोल्डर नहीं है
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = कीरिंग को लॉक नहीं किया जा सका, इसलिए वह जैसी थी वैसी ही है

# Said when another program was writing the keyring for too long.
keyring-error-busy = कोई और प्रोग्राम कीरिंग लिख रहा है। फिर कोशिश करें।
