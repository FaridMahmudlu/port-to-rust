# Prints the -D flags that point the C API at the Rust symbols for key size $1.
renames() {
  local f
  for f in AES_init_ctx AES_init_ctx_iv AES_ctx_set_iv AES_ECB_encrypt AES_ECB_decrypt \
           AES_CBC_encrypt_buffer AES_CBC_decrypt_buffer AES_CTR_xcrypt_buffer; do
    printf -- '-D%s=%s__%s ' "$f" "$f" "$1"
  done
}
keyflag() { case $1 in 128) echo "";; 192) echo "-DAES192=1";; 256) echo "-DAES256=1";; esac; }
