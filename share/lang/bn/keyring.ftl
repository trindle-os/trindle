# machine translated (Bengali), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = কীরিং চালু করুন

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = কীরিং খুলুন

# Heading over the password box, and the tip shown in the box while it is empty.
# SAFETY: needs a human review before it ships
keyring-password = পাসওয়ার্ড

# Main button at the bottom of the password window that checks the password.
# SAFETY: needs a human review before it ships
keyring-unlock = খুলুন

# Button at the bottom of the password window that closes it without unlocking.
# SAFETY: needs a human review before it ships
keyring-cancel = বাতিল করুন


# Shown under the password box while the password is being checked.
keyring-checking = যাচাই করা হচ্ছে…

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = একটি প্রোগ্রাম একটি পাসওয়ার্ড নিরাপদে রাখতে চায়। কীরিং চালু করতে লগইন পাসওয়ার্ড লিখুন। এরপর লগইনের সময় এটি নিজে থেকেই খোলে।

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = কীরিং যে পাসওয়ার্ড দিয়ে তৈরি, লগইন পাসওয়ার্ড সেটি নয়। পুরনো পাসওয়ার্ডটি একবার লিখুন। এরপর লগইনের সময় কীরিং নিজে থেকেই খোলে।

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = লগইনের সময় কোনো পাসওয়ার্ড লেখা হয়নি (আঙুলের ছাপ বা স্বয়ংক্রিয় লগইন), তাই কীরিং নিজে থেকে খুলতে পারেনি। লগইন পাসওয়ার্ড লিখুন।

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = একটি প্রোগ্রাম একটি সংরক্ষিত পাসওয়ার্ড চায়। কীরিং খুলতে লগইন পাসওয়ার্ড লিখুন।

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = কীরিং বন্ধ হয়ে গেছে

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = কীরিংয়ের পাসওয়ার্ড ভুল

# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = কীরিং ফাইলটি নষ্ট, তাই Trindle এটিতে কোনো পরিবর্তন করেনি

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = লগইন পাসওয়ার্ড ভুল

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = পাসওয়ার্ড ভুল।

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = পুরনো কীরিং বন্ধ হয়নি।

# Said when the keyring is locked and cannot be used.
# SAFETY: needs a human review before it ships
keyring-error-locked = কীরিং বন্ধ (তালা দেওয়া) আছে

# Said when the password given does not open the keyring.
# SAFETY: needs a human review before it ships
keyring-error-wrong-password = কীরিংয়ের পাসওয়ার্ড ভুল

# Said when the collection or item asked for is not there.
keyring-error-no-such = ওই জিনিসটি নেই

# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = কীরিং ফাইলটি নষ্ট


# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = অনুরোধ করেছে: { $program }

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = কীরিং চালু হচ্ছে। আবার চেষ্টা করুন।

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = একটি প্রোগ্রাম যে নিজেকে { $name } বলে


# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = কীরিং ওই পাসওয়ার্ডের কিছু অক্ষর ব্যবহার করতে পারে না।

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = একটি নতুন Trindle কীরিং তৈরি করেছে, তাই এটি বদলানো হয়নি

# Said when the keyring could not be written because the disk is full.
keyring-error-full = ডিস্ক ভরে গেছে, তাই কীরিং বদলানো হয়নি

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = হোম ফোল্ডারে লেখা যায় না, তাই কীরিং বদলানো হয়নি

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = কীরিং লেখা যায়নি, তাই এটি আগের মতোই আছে
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = কীরিং রাখার মতো কোনো ফোল্ডার নেই
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = কীরিং তালা দেওয়া যায়নি, তাই এটি আগের মতোই আছে

# Said when another program was writing the keyring for too long.
keyring-error-busy = অন্য কিছু কীরিং লিখছে। আবার চেষ্টা করুন।
