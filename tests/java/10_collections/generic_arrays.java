// style: class
import java.util.*;
public class generic_arrays { public static void main(String[] a) {
  List<Integer>[] adj = new ArrayList[3];
  for (int i = 0; i < 3; i++) adj[i] = new ArrayList<>();
  adj[0].add(4); System.out.println(adj[0].get(0) + 1);
  List<Integer>[] g = (List<Integer>[]) new List[2]; g[0] = new LinkedList<>(); System.out.println(g[0]);
  List[] raw = new List[2]; 
  List<List<Integer>> ll = List.of(List.of(1)); List<Integer>[] arr = ll.toArray(new List[0]); System.out.println(arr[0]);
}}
