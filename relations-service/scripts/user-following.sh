#!/bin/sh
exec docker exec fb-news-feed-scylladb-1 cqlsh -e 'SELECT * FROM fb.user_following;'
