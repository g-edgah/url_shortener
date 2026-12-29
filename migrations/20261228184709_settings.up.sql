create table if not exists settings
(
    id                          text default 'DEFAULT_SETTINGS' not null primary key,
    encrypted_global_api_key    text                            not null
);

insert into settings (encrypted_global_api_key) values ('f36a19cab94f487fd5ba8a478661856a416fe6762c3938368061c682a91060d1');