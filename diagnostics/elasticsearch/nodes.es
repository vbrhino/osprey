# title: Nodes
# engine: elasticsearch
GET /_cat/nodes?format=json&h=name,ip,node.role,master,heap.percent,heap.current,heap.max,ram.percent,cpu,load_1m,disk.used_percent,disk.used,disk.total&s=name
