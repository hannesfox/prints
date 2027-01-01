import { useQuery } from "@tanstack/react-query";
import * as api from "@/api/commands";

export const useStatistics = () => useQuery({ queryKey: ["statistics"], queryFn: api.getStatistics });
