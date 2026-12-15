# unsteghide
breaking steghide

basically 
- steghide isn't secure, it hashes passwords with md5 (without salt)
- steghide uses that hash to extract the encrypted file
- steghide uses the same password to encrypt the hidden file
- steghide can detect if a given file has a data hidden with a given password/hash
- it should be possible to do dictionary, brute force and rainbow table attacks against steghide

my plan is to make a tool to that can be used to extract a hidden file from a steghide file
- im going to focus on bmp files first