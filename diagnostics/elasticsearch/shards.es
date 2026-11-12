# title: Shards
# engine: elasticsearch
GET /_cat/shards?format=json&h=index,shard,prirep,state,docs,store,node,unassigned.reason&s=state,index
