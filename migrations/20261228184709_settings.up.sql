create table if not exists settings
(
    id                          text default 'DEFAULT_SETTINGS' not null primary key,
    encrypted_global_api_key    text                            not null
);

insert into settings (encrypted_global_api_key) values ('usually_encrypted_key');