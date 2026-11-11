# title: Indices
# engine: elasticsearch
GET /_cat/indices?format=json&h=index,health,status,pri,rep,docs.count,docs.deleted,store.size,search.query_total,indexing.index_total&s=index
GET /_all/_settings/index.number_of_shards,index.number_of_replicas,index.refresh_interval?flat_settings=true&include_defaults=true
